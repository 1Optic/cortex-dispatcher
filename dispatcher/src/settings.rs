use std::collections::HashSet;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read};
use std::path::{Path, PathBuf};

use flate2::read::GzDecoder;
use regex::Regex;

#[cfg(target_os = "linux")]
use inotify::WatchMask;

use chrono::prelude::{DateTime, Utc};

use crate::base_types;

use serde::{Deserialize, Serialize};

fn default_false() -> bool {
    false
}

fn default_true() -> bool {
    true
}

trait FileFilter {
    fn file_matches<P: AsRef<Path>>(&self, path: P) -> io::Result<bool>;
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RegexFilter {
    #[serde(with = "serde_regex")]
    pattern: Regex,
}

impl FileFilter for RegexFilter {
    fn file_matches<P: AsRef<Path>>(&self, path: P) -> io::Result<bool> {
        Ok(path
            .as_ref()
            .file_name()
            .is_some_and(|file_name| self.pattern.is_match(&file_name.to_string_lossy())))
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GzipContentRegexFilter {
    #[serde(with = "serde_regex")]
    pattern: Regex,
}

impl FileFilter for GzipContentRegexFilter {
    fn file_matches<P: AsRef<Path>>(&self, path: P) -> io::Result<bool> {
        match_gzip_content(File::open(path)?, &self.pattern)
    }
}

const GZIP_CONTENT_MATCH_LINES: usize = 10;

fn match_gzip_content<R: Read>(reader: R, regex: &Regex) -> io::Result<bool> {
    let decoder = GzDecoder::new(reader);
    let reader = BufReader::with_capacity(4 * 1024, decoder);

    for line in reader.lines().take(GZIP_CONTENT_MATCH_LINES) {
        if regex.is_match(&line?) {
            return Ok(true);
        }
    }

    Ok(false)
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum Filter {
    Regex(RegexFilter),
    GzipContentRegex(GzipContentRegexFilter),
    All,
}

impl Filter {
    pub fn file_matches<P: AsRef<Path>>(&self, path: P) -> io::Result<bool> {
        match self {
            Filter::Regex(r) => r.file_matches(path),
            Filter::GzipContentRegex(r) => r.file_matches(path),
            Filter::All => Ok(true),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Connection {
    pub source: String,
    pub target: String,
    pub filter: Option<Filter>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum FileSystemEvent {
    Access,
    Attrib,
    CloseWrite,
    CloseNoWrite,
    Create,
    Delete,
    DeleteSelf,
    Modify,
    MoveSelf,
    MovedFrom,
    MovedTo,
    Open,
    AllEvents,
}

#[cfg(target_os = "linux")]
impl FileSystemEvent {
    pub fn watch_mask(&self) -> WatchMask {
        match self {
            Self::Access => WatchMask::ACCESS,
            Self::Attrib => WatchMask::ATTRIB,
            Self::CloseWrite => WatchMask::CLOSE_WRITE,
            Self::CloseNoWrite => WatchMask::CLOSE_NOWRITE,
            Self::Create => WatchMask::CREATE,
            Self::Delete => WatchMask::DELETE,
            Self::DeleteSelf => WatchMask::DELETE_SELF,
            Self::Modify => WatchMask::MODIFY,
            Self::MoveSelf => WatchMask::MOVE_SELF,
            Self::MovedFrom => WatchMask::MOVED_FROM,
            Self::MovedTo => WatchMask::MOVED_TO,
            Self::Open => WatchMask::OPEN,
            Self::AllEvents => WatchMask::ALL_EVENTS,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FileComparison {
    pub size: bool,
    pub modified: bool,
    pub hash: bool,
}

impl FileComparison {
    pub fn equal(
        &self,
        file_info: &base_types::FileInfo,
        size: u64,
        modified: DateTime<Utc>,
        hash: Option<String>,
    ) -> bool {
        if self.size && (file_info.size as u64) != size {
            return false;
        }

        if self.modified && file_info.modified != modified {
            return false;
        }

        if self.hash && file_info.hash != hash {
            return false;
        }

        true
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum Deduplication {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "check")]
    Check(FileComparison),
    #[serde(rename = "name")]
    Name,
}

fn default_directory_source_deduplication() -> Deduplication {
    Deduplication::Check(FileComparison {
        size: false,
        modified: false,
        hash: true,
    })
}

/// A local directory where files can be placed that will be picked up for
/// dispatching.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DirectorySource {
    /// The name of this source
    pub name: String,
    /// The directory to monitor for new files.
    pub directory: PathBuf,
    /// Set to true to recursively descend in subdirectories.
    #[serde(default = "default_true")]
    pub recursive: bool,
    /// A list of file system events that can trigger the intake of files in
    /// this source.
    pub events: Vec<FileSystemEvent>,
    /// A filter to ingest only certain files in the source directory.
    pub filter: Option<Filter>,
    /// Set to a file comparison method to prevent the same file from being
    /// dispatched multiple times, or None if no deduplication must be
    /// performed.
    #[serde(default = "default_directory_source_deduplication")]
    pub deduplication: Deduplication,
    #[serde(default = "default_false")]
    pub unpack_before_hash: bool,
    /// Set to true to remove the source file after ingestion
    #[serde(default = "default_true")]
    pub delete: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RabbitMQNotify {
    pub message_template: String,
    pub address: String,
    pub exchange: String,
    pub routing_key: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum Notify {
    #[serde(rename = "rabbitmq")]
    RabbitMQ(RabbitMQNotify),
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum LocalTargetMethod {
    Copy,
    Symlink,
    Hardlink,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DirectoryTarget {
    pub name: String,
    pub directory: PathBuf,
    #[serde(default = "default_local_target_method")]
    pub method: LocalTargetMethod,
    pub overwrite: bool,
    pub notify: Option<Notify>,
    pub permissions: u32,
}

fn default_local_target_method() -> LocalTargetMethod {
    LocalTargetMethod::Hardlink
}

fn default_sftp_source_deduplication() -> Deduplication {
    Deduplication::Check(FileComparison {
        size: true,
        modified: true,
        hash: false,
    })
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SftpSource {
    pub name: String,
    pub address: String,
    pub username: String,
    pub password: Option<String>,
    pub key_file: Option<PathBuf>,
    #[serde(default = "default_thread_count")]
    pub thread_count: usize,
    #[serde(default = "default_false")]
    pub compress: bool,
    #[serde(default = "default_sftp_source_deduplication")]
    pub deduplication: Deduplication,
}

/// Default Sftp downloader thread count
fn default_thread_count() -> usize {
    1
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Storage {
    pub directory: PathBuf,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TarExtractor {
    pub directory: PathBuf,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CommandQueue {
    pub address: String,
}

fn default_retention() -> String {
    "365d".to_string()
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SqliteConfig {
    pub path: PathBuf,
    #[serde(default = "default_retention")]
    pub retention: String,
}

impl SqliteConfig {
    fn parse_retention_value(value: &str) -> Option<(i64, &'static str)> {
        let normalized = value.trim().to_ascii_lowercase();
        let number = normalized
            .strip_suffix('d')
            .or_else(|| normalized.strip_suffix('h'))?;
        let count = number.parse::<i64>().ok()?;
        let unit = if normalized.ends_with('d') {
            "days"
        } else {
            "hours"
        };

        Some((count, unit))
    }

    pub fn retention_modifier(&self) -> String {
        Self::parse_retention_value(&self.retention)
            .map(|(count, unit)| format!("-{} {}", count, unit))
            .unwrap_or_else(|| "-365 days".to_string())
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct HttpServer {
    pub address: std::net::SocketAddr,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Settings {
    pub storage: Storage,
    pub command_queue: CommandQueue,
    #[serde(default = "default_directory_sources")]
    pub directory_sources: Vec<DirectorySource>,
    #[serde(default = "default_directory_targets")]
    pub directory_targets: Vec<DirectoryTarget>,
    #[serde(default = "default_sftp_sources")]
    pub sftp_sources: Vec<SftpSource>,
    #[serde(default)]
    pub tar_extractors: Vec<TarExtractor>,
    #[serde(default = "default_true")]
    pub tar_extractors_enabled: bool,
    pub connections: Vec<Connection>,
    pub sqlite: SqliteConfig,
    pub http_server: HttpServer,
    #[serde(default = "default_scan_interval")]
    pub scan_interval: u64,
}

impl Settings {
    pub fn validate(&self) -> anyhow::Result<()> {
        let mut seen_directories = HashSet::new();

        for directory_source in &self.directory_sources {
            if !seen_directories.insert(directory_source.directory.clone()) {
                return Err(anyhow::anyhow!(
                    "duplicate directory_sources directory configured: '{}'",
                    directory_source.directory.to_string_lossy()
                ));
            }
        }

        Ok(())
    }
}

/// Default directory scan (sweep) interval
fn default_scan_interval() -> u64 {
    60_000
}

fn default_directory_sources() -> Vec<DirectorySource> {
    vec![]
}

fn default_directory_targets() -> Vec<DirectoryTarget> {
    vec![]
}

fn default_sftp_sources() -> Vec<SftpSource> {
    vec![]
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            storage: Storage {
                directory: PathBuf::from("/cortex/storage"),
            },
            command_queue: CommandQueue {
                address: "127.0.0.1:5672".parse().unwrap(),
            },
            directory_sources: vec![DirectorySource {
                name: "mixed-directory".to_string(),
                directory: PathBuf::from("/cortex/incoming"),
                events: vec![FileSystemEvent::MovedTo, FileSystemEvent::CloseWrite],
                filter: None,
                recursive: true,
                deduplication: Deduplication::Check(FileComparison {
                    size: false,
                    modified: false,
                    hash: true,
                }),
                unpack_before_hash: false,
                delete: true,
            }],
            directory_targets: vec![DirectoryTarget {
                name: "red".to_string(),
                directory: PathBuf::from("/cortex/storage/red-consumer"),
                method: LocalTargetMethod::Hardlink,
                overwrite: true,
                notify: Some(Notify::RabbitMQ(RabbitMQNotify {
                    message_template: "".to_string(),
                    address: "127.0.0.1:5672".parse().unwrap(),
                    exchange: "".to_string(),
                    routing_key: "red-consumer".to_string(),
                })),
                permissions: 100,
            }],
            sftp_sources: vec![
                SftpSource {
                    name: "red".to_string(),
                    address: "127.0.0.1:22".parse().unwrap(),
                    username: "cortex".to_string(),
                    password: Some("password".to_string()),
                    key_file: None,
                    compress: false,
                    thread_count: 4,
                    deduplication: Deduplication::Check(FileComparison {
                        size: true,
                        modified: true,
                        hash: false,
                    }),
                },
                SftpSource {
                    name: "blue".to_string(),
                    address: "127.0.0.1:22".parse().unwrap(),
                    username: "cortex".to_string(),
                    password: Some("password".to_string()),
                    key_file: None,
                    compress: false,
                    thread_count: 4,
                    deduplication: Deduplication::Check(FileComparison {
                        size: true,
                        modified: true,
                        hash: false,
                    }),
                },
            ],
            tar_extractors: vec![],
            tar_extractors_enabled: true,
            connections: vec![],
            sqlite: SqliteConfig {
                path: PathBuf::from("cortex.db"),
                retention: default_retention(),
            },
            http_server: HttpServer {
                address: "0.0.0.0:56008".parse().unwrap(),
            },
            scan_interval: 60_000,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::{Cursor, Write};
    use std::sync::atomic::{AtomicUsize, Ordering};

    use flate2::Compression;
    use flate2::write::GzEncoder;
    use regex::Regex;

    use super::{Filter, GzipContentRegexFilter, RegexFilter, match_gzip_content};

    static NEXT_TEMP_FILE: AtomicUsize = AtomicUsize::new(0);

    fn gzip(contents: &str) -> Vec<u8> {
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(contents.as_bytes()).unwrap();
        encoder.finish().unwrap()
    }

    #[test]
    fn gzip_content_filter_matches_within_first_ten_lines() {
        let contents = (1..=10)
            .map(|line| {
                if line == 10 {
                    "MATCH\n".to_string()
                } else {
                    format!("line {line}\n")
                }
            })
            .collect::<String>();
        let regex = Regex::new("MATCH").unwrap();

        assert!(match_gzip_content(Cursor::new(gzip(&contents)), &regex).unwrap());
    }

    #[test]
    fn gzip_content_filter_ignores_lines_after_first_ten() {
        let contents = format!(
            "{}\nMATCH\n",
            (1..=10)
                .map(|n| format!("line {n}"))
                .collect::<Vec<_>>()
                .join("\n")
        );
        let regex = Regex::new("MATCH").unwrap();

        assert!(!match_gzip_content(Cursor::new(gzip(&contents)), &regex).unwrap());
    }

    #[test]
    fn gzip_content_filter_reports_invalid_gzip_data() {
        let regex = Regex::new("MATCH").unwrap();

        assert!(match_gzip_content(Cursor::new(b"not gzip".to_vec()), &regex).is_err());
    }

    #[test]
    fn gzip_content_filter_matches_compressed_files() {
        let path = std::env::temp_dir().join(format!(
            "cortex-dispatcher-gzip-filter-{}-{}.gz",
            std::process::id(),
            NEXT_TEMP_FILE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::write(&path, gzip("TYPE=red\n")).unwrap();
        let filter = Filter::GzipContentRegex(GzipContentRegexFilter {
            pattern: Regex::new("^TYPE=red$").unwrap(),
        });

        let result = filter.file_matches(&path);
        fs::remove_file(path).unwrap();

        assert!(result.unwrap());
    }

    #[test]
    fn gzip_content_filter_deserializes_from_yaml() {
        let filter: Filter =
            serde_yaml_ng::from_str("!GzipContentRegex\npattern: '^TYPE=red$'\n").unwrap();
        let gzip_filter = match filter {
            Filter::GzipContentRegex(filter) => filter,
            _ => panic!("expected gzip content filter"),
        };

        assert!(match_gzip_content(Cursor::new(gzip("TYPE=red\n")), &gzip_filter.pattern).unwrap());
    }

    #[test]
    fn filename_filter_still_matches_file_names() {
        let filter = Filter::Regex(RegexFilter {
            pattern: Regex::new(r"\.xml$").unwrap(),
        });

        assert!(filter.file_matches("sample.xml").unwrap());
        assert!(!filter.file_matches("sample.txt").unwrap());
    }
}
