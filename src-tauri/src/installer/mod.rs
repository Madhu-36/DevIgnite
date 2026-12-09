pub mod resolver;
pub mod semver;

use crate::error::{AppError, Result};
use futures_util::StreamExt;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use tokio::fs::File;
use tokio::io::AsyncWriteExt;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DownloadProgress {
    pub tool_name: String,
    pub version: String,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub percentage: f32,
}

impl DownloadProgress {
    pub fn new(
        tool_name: &str,
        version: &str,
        downloaded_bytes: u64,
        total_bytes: Option<u64>,
    ) -> Self {
        let percentage = match total_bytes {
            Some(total) if total > 0 => ((downloaded_bytes as f64 / total as f64) * 100.0) as f32,
            _ => 0.0,
        };
        Self {
            tool_name: tool_name.to_string(),
            version: version.to_string(),
            downloaded_bytes,
            total_bytes,
            percentage,
        }
    }
}

pub fn get_known_checksum(tool: &str, version: &str, os: &str, arch: &str) -> Option<&'static str> {
    match (tool, version, os, arch) {
        ("node", "20.11.0", "windows", "x64") => {
            Some("e76bcfdbe5062a74c43ba7db3bc61b2e65c92cda19c0b115456c6f78f9f68882")
        }
        ("node", "18.19.0", "windows", "x64") => {
            Some("8272ea87a7164ff50d7e8286a073f15c48bbfb17781b490f237ef1b423f03b5f")
        }
        ("go", "1.22.0", "windows", "amd64") => {
            Some("f61dc7824147076a582fae2e28a6fbe857ab349f4c3983286f91ecba3a2e3797")
        }
        _ => None,
    }
}

pub fn resolve_mirror_url(tool: &str, original_url: &str, mirror_base: Option<&str>) -> String {
    if let Some(base) = mirror_base {
        let trimmed = base.trim().trim_end_matches('/');
        if !trimmed.is_empty() && tool == "node" && original_url.contains("nodejs.org/dist") {
            return original_url.replace("https://nodejs.org/dist", trimmed);
        }
    }
    original_url.to_string()
}

pub fn create_http_client() -> Client {
    Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .build()
        .unwrap_or_else(|_| Client::new())
}

pub async fn download_and_verify_with_progress<F>(
    tool_name: &str,
    version: &str,
    url: &str,
    output_path: &PathBuf,
    expected_sha256: Option<&str>,
    on_progress: Option<F>,
) -> Result<String>
where
    F: Fn(DownloadProgress),
{
    let client = create_http_client();
    let res = client.get(url).send().await?.error_for_status()?;
    let total_bytes = res.content_length();

    let mut file = File::create(output_path).await?;
    let mut hasher = Sha256::new();
    let mut stream = res.bytes_stream();
    let mut downloaded_bytes: u64 = 0;

    while let Some(chunk_result) = stream.next().await {
        let chunk = chunk_result?;
        file.write_all(&chunk).await?;
        hasher.update(&chunk);
        downloaded_bytes += chunk.len() as u64;

        if let Some(ref cb) = on_progress {
            cb(DownloadProgress::new(
                tool_name,
                version,
                downloaded_bytes,
                total_bytes,
            ));
        }
    }

    file.flush().await?;

    let hash = format!("{:x}", hasher.finalize());

    if let Some(expected) = expected_sha256 {
        if !expected.eq_ignore_ascii_case(&hash) {
            let _ = tokio::fs::remove_file(output_path).await;
            return Err(AppError::ChecksumMismatch {
                expected: expected.to_string(),
                actual: hash,
            });
        }
    }

    Ok(hash)
}

pub async fn download_and_verify(
    url: &str,
    output_path: &PathBuf,
    expected_sha256: Option<&str>,
) -> Result<String> {
    download_and_verify_with_progress(
        "runtime",
        "latest",
        url,
        output_path,
        expected_sha256,
        None::<fn(DownloadProgress)>,
    )
    .await
}

pub fn unpack_archive(archive_path: &PathBuf, dest_dir: &PathBuf) -> Result<()> {
    if !dest_dir.exists() {
        std::fs::create_dir_all(dest_dir)?;
    }

    let ext = archive_path
        .extension()
        .unwrap_or_default()
        .to_string_lossy();
    let file = std::fs::File::open(archive_path)?;

    if ext.eq_ignore_ascii_case("zip") {
        let mut archive =
            zip::ZipArchive::new(file).map_err(|e| AppError::Installation(e.to_string()))?;
        for i in 0..archive.len() {
            let mut file = archive
                .by_index(i)
                .map_err(|e| AppError::Installation(e.to_string()))?;
            let outpath = match file.enclosed_name() {
                Some(path) => dest_dir.join(path),
                None => continue, // Prevents Zip-Slip traversal by dropping invalid paths
            };

            if (*file.name()).ends_with('/') {
                std::fs::create_dir_all(&outpath)?;
            } else {
                if let Some(p) = outpath.parent() {
                    if !p.exists() {
                        std::fs::create_dir_all(p)?;
                    }
                }
                let mut outfile = std::fs::File::create(&outpath)?;
                std::io::copy(&mut file, &mut outfile)?;
            }

            // On Unix, extract permissions if available
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if let Some(mode) = file.unix_mode() {
                    std::fs::set_permissions(&outpath, std::fs::Permissions::from_mode(mode))?;
                }
            }
        }
    } else if ext.eq_ignore_ascii_case("gz") || ext.eq_ignore_ascii_case("tgz") {
        use flate2::read::GzDecoder;
        use tar::Archive;
        let tar = GzDecoder::new(file);
        let mut archive = Archive::new(tar);

        for entry in archive
            .entries()
            .map_err(|e| AppError::Installation(e.to_string()))?
        {
            let mut entry = entry.map_err(|e| AppError::Installation(e.to_string()))?;
            let path = entry
                .path()
                .map_err(|e| AppError::Installation(e.to_string()))?;

            // Manual Zip-Slip prevention for tar
            if path.components().any(|c| {
                matches!(
                    c,
                    std::path::Component::ParentDir | std::path::Component::RootDir
                )
            }) {
                continue;
            }

            entry
                .unpack_in(dest_dir)
                .map_err(|e| AppError::Installation(e.to_string()))?;
        }
    } else {
        return Err(AppError::Installation(format!(
            "Unsupported archive format: {}",
            ext
        )));
    }

    Ok(())
}

pub fn sha256_file_digest(path: &std::path::Path) -> Result<String> {
    use std::io::Read;

    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 65536];

    loop {
        let read = file.read(&mut buf)?;
        if read == 0 {
            break;
        }
        hasher.update(&buf[..read]);
    }

    Ok(format!("{:x}", hasher.finalize()))
}

pub fn list_archive_entries_preview(
    archive_path: &std::path::Path,
    limit: usize,
) -> Result<Vec<String>> {
    let ext = archive_path
        .extension()
        .unwrap_or_default()
        .to_string_lossy();
    let file = std::fs::File::open(archive_path)?;
    let mut entries = Vec::new();

    if ext.eq_ignore_ascii_case("zip") {
        let mut archive =
            zip::ZipArchive::new(file).map_err(|e| AppError::Installation(e.to_string()))?;
        for i in 0..archive.len().min(limit) {
            let entry = archive
                .by_index(i)
                .map_err(|e| AppError::Installation(e.to_string()))?;
            entries.push(entry.name().to_string());
        }
    } else if ext.eq_ignore_ascii_case("gz") || ext.eq_ignore_ascii_case("tgz") {
        use flate2::read::GzDecoder;
        use tar::Archive;
        let tar = GzDecoder::new(file);
        let mut archive = Archive::new(tar);
        for item in archive
            .entries()
            .map_err(|e| AppError::Installation(e.to_string()))?
            .take(limit)
        {
            let entry = item.map_err(|e| AppError::Installation(e.to_string()))?;
            if let Ok(path) = entry.path() {
                entries.push(path.to_string_lossy().into_owned());
            }
        }
    }

    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve_mirror_url_none() {
        let url = "https://nodejs.org/dist/v20.11.0/node-v20.11.0-win-x64.zip";
        let resolved = resolve_mirror_url("node", url, None);
        assert_eq!(resolved, url);
    }

    #[test]
    fn test_resolve_mirror_url_custom() {
        let url = "https://nodejs.org/dist/v20.11.0/node-v20.11.0-win-x64.zip";
        let resolved = resolve_mirror_url("node", url, Some("https://npmmirror.com/mirrors/node/"));
        assert_eq!(
            resolved,
            "https://npmmirror.com/mirrors/node/v20.11.0/node-v20.11.0-win-x64.zip"
        );
    }

    #[test]
    fn test_resolve_mirror_url_non_matching_tool() {
        let url = "https://golang.org/dl/go1.22.0.windows-amd64.zip";
        let resolved = resolve_mirror_url("go", url, Some("https://npmmirror.com/mirrors/node/"));
        assert_eq!(resolved, url);
    }

    #[test]
    fn test_download_progress_percentage() {
        let progress = DownloadProgress::new("node", "20.11.0", 50, Some(200));
        assert!((progress.percentage - 25.0).abs() < 0.01);

        let unknown = DownloadProgress::new("node", "20.11.0", 50, None);
        assert_eq!(unknown.percentage, 0.0);
    }

    #[test]
    fn test_get_known_checksum_lookup() {
        assert!(get_known_checksum("node", "20.11.0", "windows", "x64").is_some());
        assert!(get_known_checksum("node", "99.99.99", "windows", "x64").is_none());
    }

    #[test]
    fn test_sha256_file_digest_matches_known_vector() {
        let temp = std::env::temp_dir().join("devignite_sha256_test.bin");
        std::fs::write(&temp, b"hello").unwrap();
        let digest = sha256_file_digest(&temp).unwrap();
        assert_eq!(
            digest,
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        );
        let _ = std::fs::remove_file(&temp);
    }

    #[test]
    fn test_zip_slip_prevention_and_preview() {
        use std::io::Write;

        let base = std::env::temp_dir().join("devignite_zip_slip_test");
        let _ = std::fs::remove_dir_all(&base);
        let extract_dir = base.join("nested").join("extract");
        std::fs::create_dir_all(&base).unwrap();
        let zip_path = base.join("bundle.zip");

        {
            let file = std::fs::File::create(&zip_path).unwrap();
            let mut writer = zip::ZipWriter::new(file);
            let options = zip::write::FileOptions::default()
                .compression_method(zip::CompressionMethod::Stored);

            writer.start_file("bin/tool.exe", options).unwrap();
            writer.write_all(b"safe").unwrap();

            writer.start_file("../../evil.txt", options).unwrap();
            writer.write_all(b"blocked").unwrap();
            writer.finish().unwrap();
        }

        let preview = list_archive_entries_preview(&zip_path, 10).unwrap();
        assert_eq!(preview.len(), 2);

        unpack_archive(&zip_path, &extract_dir).unwrap();
        assert!(extract_dir.join("bin").join("tool.exe").exists());
        assert!(!base.join("evil.txt").exists());

        let _ = std::fs::remove_dir_all(&base);
    }
}
