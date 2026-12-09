export type SupportedTool = 'node' | 'python' | 'go' | 'rust';

export interface Runtime {
  id: number;
  tool_name: string;
  version: string;
  path: string;
  sha256_checksum: string;
  is_active: boolean;
  installed_at: string;
}

export interface DiagnosticReport {
  symlink_healthy: boolean;
  symlink_target: string | null;
  devignite_in_path: boolean;
  permissions_ok: boolean;
  error_details: string[];
  auto_fix_available: boolean;
  windows_developer_mode: boolean;
  health_score: number;
  is_healthy: boolean;
}

export interface AutoFixResult {
  fixed_items: string[];
  remaining_errors: string[];
  success: boolean;
}

export interface PathStatus {
  devignite_in_path: boolean;
  path_entries: string[];
  potential_collisions: string[];
}

export interface DownloadProgress {
  tool_name: string;
  version: string;
  downloaded_bytes: number;
  total_bytes: number | null;
  percentage: number;
}

export interface ToastMessage {
  id: string;
  type: 'success' | 'error' | 'info';
  message: string;
}

export interface DiskUsageStats {
  runtimes_bytes: number;
  cache_bytes: number;
  db_bytes: number;
  total_bytes: number;
}

export interface RemoteVersion {
  tool_name: string;
  version: string;
  lts: string | null;
  release_date: string | null;
  download_url: string;
}

export interface SwitchHistoryEntry {
  id: number;
  tool_name: string;
  version: string;
  switched_at: string;
}

export interface ProjectConfig {
  name?: string;
  runtimes: Record<string, string>;
}

export interface RuntimeAlias {
  tool_name: string;
  binary_name: string;
  alias_name: string;
}

export interface ConnectionTestResult {
  url: string;
  reachable: boolean;
  status_code: number | null;
  latency_ms: number;
}

export interface NetworkMirror {
  name: string;
  tool: string;
  url: string;
  region: string;
}

export interface VulnerabilityAlert {
  tool_name: string;
  version: string;
  severity: 'High' | 'Medium' | 'Info';
  title: string;
  recommendation: string;
}

export interface SecurityAuditReport {
  total_scanned: number;
  alerts: VulnerabilityAlert[];
  is_secure: boolean;
}

export interface RuntimeIntegrityResult {
  tool_name: string;
  version: string;
  exists_on_disk: boolean;
  file_count: number;
  recorded_checksum: string;
  is_valid: boolean;
  message: string;
}

export interface SandboxEnvVar {
  id: number;
  scope: string;
  var_key: string;
  var_value: string;
  updated_at: string;
}

export interface RuntimePin {
  tool_name: string;
  version: string;
  pinned_at: string;
}

export interface ActivityLogEntry {
  id: number;
  action: string;
  target: string;
  details: string;
  created_at: string;
}

export interface CacheEntry {
  filename: string;
  size_bytes: number;
  path: string;
}

export interface SystemInfo {
  os: string;
  arch: string;
  app_version: string;
  devignite_root: string;
  bin_dir: string;
}

export interface RuntimeLockEntry {
  tool_name: string;
  version: string;
  sha256_checksum: string;
  is_active: boolean;
}

export interface WorkspaceSnapshot {
  schema_version: number;
  os: string;
  arch: string;
  runtimes: RuntimeLockEntry[];
  env_vars: Record<string, string>;
}

export interface SavedSnapshotSummary {
  id: number;
  name: string;
  runtime_count: number;
  created_at: string;
}

export interface SnapshotDiffItem {
  tool_name: string;
  snapshot_version: string | null;
  current_version: string | null;
  status: string;
}

export interface SnapshotDiff {
  is_in_sync: boolean;
  changes: SnapshotDiffItem[];
}

export interface RuntimeVersionProbe {
  tool_name: string;
  version_output: string;
  executable_path: string;
  success: boolean;
}
