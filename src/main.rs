mod models;
mod scanner;
mod search;
mod storage;
mod utils;

use crate::models::{FileRecord, IndexStat, ScanStats};
use crate::scanner::scan_directory;
use crate::search::search_files;
use crate::storage::{initialize_schema, insert_files, open_database};
use crate::utils::format_size;

use std::path::Path;
use std::time::Instant;

fn main() {
    let mut stats = ScanStats::default();
    let mut records: Vec<FileRecord> = Vec::new();

    println!("\n========== ANANTA ==========\n");

    let mut connection = match open_database() {
        Ok(con) => {
            println!("[OK] Database connected");
            con
        }
        Err(err) => {
            eprintln!("[ERROR] Database connection failed: {}", err);
            return;
        }
    };

    match initialize_schema(&connection) {
        Ok(()) => println!("[OK] Database initialized"),
        Err(err) => {
            eprintln!("[ERROR] Schema initialization failed: {}", err);
            return;
        }
    }

    let path = Path::new("./benchmark_data");

    println!("\n---------- SCANNER ----------");
    println!("Scanning: {}\n", path.display());

    let scan_start = Instant::now();

    match scan_directory(path, &mut stats, &mut records) {
        Ok(()) => {}
        Err(err) => {
            eprintln!("[ERROR] Scanning failed: {}", err);
            return;
        }
    }

    let scan_duration = scan_start.elapsed();

    println!("Files          : {}", stats.files);
    println!("Directories    : {}", stats.directories);
    println!("Symlinks       : {}", stats.symlinks);
    println!("Errors         : {}", stats.errors);
    println!("Total size     : {}", format_size(stats.total_size));
    println!("Scan time      : {:.2?}", scan_duration);

    if !scan_duration.is_zero() {
        let speed = stats.files as f64 / scan_duration.as_secs_f64();
        println!("Scan speed     : {:.2} files/sec", speed);
    }

    println!("\n---------- DATABASE ----------");

    let insert_start = Instant::now();

    let index_stat = match insert_files(&records, &mut connection) {
        Ok(stat) => stat,
        Err(err) => {
            eprintln!("[ERROR] Insertion failed: {}", err);
            return;
        }
    };

    let insert_duration = insert_start.elapsed();

    println!("Records processed  : {}", index_stat.processed);
    println!("Records Changed  : {}", index_stat.changed);
    println!("Records Unchanged  : {}", index_stat.unchanged);
    println!("Indexing time : {:.2?}", insert_duration);

    if !insert_duration.is_zero() {
        let speed = index_stat.processed as f64 / insert_duration.as_secs_f64();
        println!("Indexing speed    : {:.2} records/sec", speed);
    }

    if index_stat.processed > 0 {
        let avg_time = insert_duration.div_f64(index_stat.processed as f64);

        let change_percentage = (index_stat.changed as f64 / index_stat.processed as f64) * 100.0;
        println!("Avg. record time  : {:.2?}", avg_time);
        println!("Change rate       : {:.2}%", change_percentage);
    }

    println!("\n---------- SEARCH ------------");

    let query = "assign";

    println!("Query : \"{}\"\n", query);
    search_files(&records, query);

    println!("\n==============================\n");
}
