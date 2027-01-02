use crate::models::FileRecord;
use crate::utils::format_size;

pub(crate) fn search_files(records: &[FileRecord], query: &str) {
    let query = query.to_lowercase();
    let mut count = 0;
    for record in records {
        let file_name = record.name.to_string_lossy().to_lowercase();
        if file_name.contains(&query) {
            println!("Name : {}", record.name.to_string_lossy());
            println!("Path : {}", record.path.display());
            println!("Size : {}\n", format_size(record.size));
            count += 1;
        }
    }
    println!("\n Total Files Matched : {}", count);
}
