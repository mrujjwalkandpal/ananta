use crate::models::{FileRecord, ScanStats};
use crate::utils::to_unix_timestamp;
use std::fs;
use std::path::Path;

pub(crate) fn scan_directory(
    path: &Path,
    stats: &mut ScanStats,
    records: &mut Vec<FileRecord>,
) -> std::io::Result<()> {
    let directory = fs::read_dir(path)?;
    for entry in directory {
        let file = match entry {
            Ok(file) => file,
            Err(err) => {
                stats.errors += 1;
                eprintln!("Error : {}", err);
                continue;
            }
        };

        let file_type = file.file_type();
        let name = file.file_name();
        let entry_path = file.path();

        let kind = match file_type {
            Ok(kind) => kind,
            Err(err) => {
                stats.errors += 1;
                eprintln!("Error reading {}: {}", entry_path.display(), err);
                continue;
            }
        };

        if kind.is_file() {
            stats.files += 1;
            let metadata = match file.metadata() {
                Ok(res) => res,
                Err(err) => {
                    stats.errors += 1;
                    eprintln!("Cannot read metadata for {}: {}", entry_path.display(), err);
                    continue;
                }
            };
            stats.total_size += metadata.len();

            let created_at = to_unix_timestamp(metadata.created().ok());
            let modified_at = to_unix_timestamp(metadata.modified().ok());
            let accessed_at = to_unix_timestamp(metadata.accessed().ok());

            let extension = match entry_path.extension() {
                Some(ext) => Some(ext.to_os_string()),
                None => None,
            };

            let record = FileRecord {
                name,
                path: entry_path,
                extension,
                size: metadata.len(),
                created_at,
                modified_at,
                accessed_at,
            };

            records.push(record);
        } else if kind.is_dir() {
            stats.directories += 1;

            if let Err(err) = scan_directory(&entry_path, stats, records) {
                stats.errors += 1;
                eprintln!("Cannot scan {}: {}", entry_path.display(), err);
            }
        } else if kind.is_symlink() {
            stats.symlinks += 1;
        } else {
            continue;
        }
    }
    Ok(())
}
