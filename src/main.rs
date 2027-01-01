mod models;
mod scanner;
mod search;
mod storage;
mod utils;

use crate::models::{FileRecord, ScanStats};
use crate::scanner::scan_directory;
use crate::search::search_files;
use crate::storage::{initialize_schema, insert_files, open_database};
use crate::utils::format_size;

use std::path::Path;
use std::time::Instant;

fn main() {
    let mut stats = ScanStats::default();
    let mut records: Vec<FileRecord> = Vec::new();
    let connection = match open_database() {
        Ok(con) => {
            println!("Connection Established !");
            con
        }
        Err(err) => {
            println!("Connection Cannot Established");
            return;
        }
    };
    match initialize_schema(&connection) {
        Ok(()) => println!("Database initialized successfully"),
        Err(err) => {
            eprintln!("Failed to initialize schema: {}", err);
            return;
        }
    }
    let path = Path::new("./test_data");

    let start = Instant::now();
    match scan_directory(path, &mut stats, &mut records) {
        Ok(()) => println!("Scanning completed"),
        Err(error) => {
            eprintln!("Error: {}", error);
            stats.errors += 1;
        }
    }
    insert_files(&records, &connection);
    let duration = start.elapsed();
    println!("{:#?}", stats);
    println!("Time elapsed: {:?}", duration);

    if !duration.is_zero() {
        let speed = stats.files as f64 / duration.as_secs_f64();
        println!("Scanning speed: {:.2} files/sec", speed);
    }

    println!("Total Size : {}", format_size(stats.total_size));
    println!("Records stored: {}", records.len());

    println!("\n Searched : ");
    search_files(&records, "assign");
}
