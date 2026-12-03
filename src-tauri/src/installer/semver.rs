use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemVer {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre: Option<String>,
}

impl SemVer {
    pub fn parse(input: &str) -> Option<Self> {
        let trimmed = input.trim().trim_start_matches('v');
        if trimmed.is_empty() {
            return None;
        }

        let (core, pre) = match trimmed.split_once('-') {
            Some((c, p)) => (c, Some(p.to_string())),
            None => (trimmed, None),
        };

        let parts: Vec<&str> = core.split('.').collect();
        if parts.is_empty() || parts.len() > 3 {
            return None;
        }

        let major = parts[0].parse::<u64>().ok()?;
        let minor = parts
            .get(1)
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0);
        let patch = parts
            .get(2)
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0);

        Some(Self {
            major,
            minor,
            patch,
            pre,
        })
    }
}

impl Ord for SemVer {
    fn cmp(&self, other: &Self) -> Ordering {
        self.major
            .cmp(&other.major)
            .then_with(|| self.minor.cmp(&other.minor))
            .then_with(|| self.patch.cmp(&other.patch))
            .then_with(|| match (&self.pre, &other.pre) {
                (None, None) => Ordering::Equal,
                (None, Some(_)) => Ordering::Greater,
                (Some(_), None) => Ordering::Less,
                (Some(a), Some(b)) => a.cmp(b),
            })
    }
}

impl PartialOrd for SemVer {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn is_valid_semver(version: &str) -> bool {
    SemVer::parse(version).is_some()
}

pub fn sort_versions_desc(versions: &mut [String]) {
    versions.sort_by(|a, b| match (SemVer::parse(b), SemVer::parse(a)) {
        (Some(vb), Some(va)) => vb.cmp(&va),
        _ => b.cmp(a),
    });
}

pub fn resolve_archive_filename(tool: &str, version: &str, url: &str) -> String {
    let ext = if url.ends_with(".tar.gz") {
        "tar.gz"
    } else if url.ends_with(".tgz") {
        "tgz"
    } else {
        "zip"
    };
    format!("{}-{}.{}", tool, version, ext)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_semver_parse_and_ordering() {
        let v1 = SemVer::parse("v18.19.0").unwrap();
        let v2 = SemVer::parse("20.11.0").unwrap();
        let v3 = SemVer::parse("20.11.0-rc.1").unwrap();

        assert!(v2 > v1);
        assert!(v2 > v3);
        assert!(v3 > v1);
        assert!(SemVer::parse("invalid.version").is_none());
    }

    #[test]
    fn test_sort_versions_desc() {
        let mut versions = vec![
            "18.19.0".to_string(),
            "21.6.2".to_string(),
            "20.10.0".to_string(),
            "20.11.0".to_string(),
        ];
        sort_versions_desc(&mut versions);
        assert_eq!(versions, vec!["21.6.2", "20.11.0", "20.10.0", "18.19.0"]);
    }

    #[test]
    fn test_resolve_archive_filename() {
        assert_eq!(
            resolve_archive_filename("python", "3.12.1", "https://example.com/cpython.tar.gz"),
            "python-3.12.1.tar.gz"
        );
        assert_eq!(
            resolve_archive_filename("node", "20.11.0", "https://nodejs.org/dist/node.zip"),
            "node-20.11.0.zip"
        );
    }
}
