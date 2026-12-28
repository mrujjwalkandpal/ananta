use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

#[derive(Debug, Default)]
struct ScanStats {
    files: usize,
    directories: usize,
    symlinks: usize,
    errors: usize,
    total_size: u64,
}

#[derive(Debug)]
struct FileRecord {
    name: OsString,
    path: PathBuf,
    extension: Option<OsString>,
    size: u64,
    created_at: Option<u64>,
    modified_at: Option<u64>,
    accessed_at: Option<u64>,
}
fn main() {
    let mut stats = ScanStats::default();
    let path = Path::new(".");

    let start = Instant::now();
    match scan_directory(path, &mut stats) {
        Ok(()) => println!("Scanning completed"),
        Err(error) => {
            eprintln!("Error: {}", error);
            stats.errors += 1;
        }
    }
    let duration = start.elapsed();
    println!("{:#?}", stats);
    println!("Time elapsed: {:?}", duration);

    if !duration.is_zero() {
        let speed = stats.files as f64 / duration.as_secs_f64();
        println!("Scanning speed: {:.2} files/sec", speed);
    }

    println!("Total Size : {}", format_size(stats.total_size));
}

fn scan_directory(path: &Path, stats: &mut ScanStats) -> std::io::Result<()> {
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

            println!("File: {}", name.to_string_lossy());
            println!("Created: {:?}", created_at);
            println!("Modified: {:?}", modified_at);
            println!("Accessed: {:?}", accessed_at);
            println!();

            match entry_path.extension() {
                Some(ext) => {
                    println!("{} -> {}", name.to_string_lossy(), ext.to_string_lossy());
                }
                None => {
                    println!("{} -> No Extension", name.to_string_lossy());
                }
            }
        } else if kind.is_dir() {
            stats.directories += 1;

            if let Err(err) = scan_directory(&entry_path, stats) {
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

fn format_size(bytes: u64) -> String {
    const KIB: u64 = 1024;
    const MIB: u64 = KIB * 1024;
    const GIB: u64 = MIB * 1024;
    const TIB: u64 = GIB * 1024;

    if bytes < KIB {
        format!("{bytes} B")
    } else if bytes < MIB {
        format!("{:.2} KiB", bytes as f64 / KIB as f64)
    } else if bytes < GIB {
        format!("{:.2} MiB", bytes as f64 / MIB as f64)
    } else if bytes < TIB {
        format!("{:.2} GiB", bytes as f64 / GIB as f64)
    } else {
        format!("{:.2} TiB", bytes as f64 / TIB as f64)
    }
}

fn to_unix_timestamp(time: Option<SystemTime>) -> Option<u64> {
    match time {
        Some(t) => match t.duration_since(UNIX_EPOCH) {
            Ok(duration) => Some(duration.as_secs()),
            Err(err) => {
                eprintln!("Error: {}", err);
                None
            }
        },
        None => None,
    }
}
