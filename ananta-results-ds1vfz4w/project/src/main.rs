mod models;
mod scanner;
mod search;
mod storage;
mod utils;

use crate::models::{FileRecord, ScanStats};
use crate::scanner::scan_directory;
use crate::search::search_files;
use crate::storage::{initialize_schema, insert_files};
use crate::utils::format_size;
use std::path::Path;
use std::time::Instant;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut stats = ScanStats::default();
    let mut records: Vec<FileRecord> = Vec::new();
    let mut connection = rusqlite::Connection::open("ananta.db")?;
    initialize_schema(&connection)?;
    let path = Path::new("./benchmark_data");

    println!("========== ANANTA ==========");
    println!("Scanning: {}", path.display());
    let scan_start = Instant::now();
    scan_directory(path, &mut stats, &mut records)?;
    let scan_duration = scan_start.elapsed();

    println!("Files             : {}", stats.files);
    println!("Directories       : {}", stats.directories);
    println!("Symlinks          : {}", stats.symlinks);
    println!("Errors            : {}", stats.errors);
    println!("Total size        : {}", format_size(stats.total_size));
    println!("Scan time         : {:.2?}", scan_duration);
    if !scan_duration.is_zero() {
        println!("Scan speed        : {:.2} files/sec",
                 stats.files as f64 / scan_duration.as_secs_f64());
    }

    println!("---------- DATABASE ----------");
    let before = io_bytes();
    let start = Instant::now();
    let index_stat = insert_files(&records, &mut connection)?;
    let elapsed = start.elapsed();
    let after = io_bytes();
    if let (Some((r0, w0)), Some((r1, w1))) = (before, after) {
        println!("index_read_bytes={}", r1.saturating_sub(r0));
        println!("index_write_bytes={}", w1.saturating_sub(w0));
    }
    let processed = index_stat.processed;
    println!("Records processed : {}", processed);
    println!("Records changed   : {}", index_stat.changed);
    println!("Records unchanged : {}", index_stat.unchanged);
    if processed > 0 {
        println!("Change rate       : {:.2}%", 100.0 * index_stat.changed as f64 / processed as f64);
    }
    println!("Indexing time     : {:.2?}", elapsed);
    println!("index_ns={}", elapsed.as_nanos());
    if !elapsed.is_zero() {
        println!("Indexing speed    : {:.2} records/sec",
                 processed as f64 / elapsed.as_secs_f64());
    }
    if processed > 0 {
        println!("Avg. record time  : {:.2?}", elapsed.div_f64(processed as f64));
    }

    println!("---------- SEARCH ----------");
    let query = "assign";
    println!("Query: {}", query);
    search_files(&records, query);
    drop(connection);
    if let Some((read, written)) = io_bytes() {
        println!("read_bytes={read}");
        println!("write_bytes={written}");
    }
    Ok(())
}

// A self-snapshot avoids racing the sampler when a fast process exits.
fn io_bytes() -> Option<(u64, u64)> {
    let text = std::fs::read_to_string("/proc/self/io").ok()?;
    let value = |key: &str| {
        text.lines().find_map(|line| line.strip_prefix(key))?.trim().parse::<u64>().ok()
    };
    Some((value("read_bytes:")?, value("write_bytes:")?))
}
