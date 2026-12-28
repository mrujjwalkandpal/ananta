use std::fs;
use std::path::Path;

#[derive(Debug, Default)]
struct ScanStats {
    files: usize,
    directories: usize,
    symlinks: usize,
    errors: usize,
}
fn main() {
    let mut stats = ScanStats::default();
    let path = Path::new("./test_data");

    match scan_directory(path, &mut stats) {
        Ok(()) => println!("Scanning completed"),
        Err(error) => {
            eprintln!("Error: {}", error);
            stats.errors += 1;
        }
    }
    println!("{:#?}", stats);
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
            print!("[FILE]");
            stats.files += 1;
        } else if kind.is_dir() {
            print!("[DIR]");
            stats.directories += 1;
        } else if kind.is_symlink() {
            print!("[SYM]");
            stats.symlinks += 1;
        } else {
            print!("[OTHER]");
        }

        println!(" {}", name.to_string_lossy());
        println!(" {}", entry_path.display());

        if kind.is_dir() {
            if let Err(err) = scan_directory(&entry_path, stats) {
                stats.errors += 1;
                eprintln!("Cannot scan {}: {}", entry_path.display(), err);
            }
        }
    }
    Ok(())
}
