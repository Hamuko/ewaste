use clap::Parser;
use rayon::prelude::*;
use std::path::{Path, PathBuf};
use std::{fs, io};

mod filesize;

#[derive(Parser)]
#[command(version, about)]
/// Scan directory for embedded art
struct Cli {
    /// Directory to scan
    directory: PathBuf,

    /// Ignore directories with the given name. Can be used multiple times.
    #[arg(long)]
    ignore: Vec<String>,
}

struct Entry {
    path: PathBuf,
    is_directory: bool,
    size: usize,
}

impl Entry {
    fn from_file(file: fs::DirEntry) -> Option<Self> {
        let path = file.path();
        let is_directory = match file.file_type() {
            Ok(file_type) => file_type.is_dir(),
            Err(_) => path.is_dir(),
        };
        if is_directory {
            return Some(Self {
                path,
                is_directory,
                size: 0,
            });
        }
        if let Ok(size) = read_file_id3v2_contents(&path) {
            return Some(Self {
                path,
                is_directory,
                size,
            });
        }
        None
    }
}

impl Ord for Entry {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.path
            .as_os_str()
            .to_ascii_lowercase()
            .cmp(&other.path.as_os_str().to_ascii_lowercase())
    }
}

impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Entry {
    fn eq(&self, other: &Self) -> bool {
        self.path == other.path
    }
}

impl Eq for Entry {}

/// Read the total amount of space ID3v2 images take in a file.
fn read_file_id3v2_contents(path: &Path) -> Result<usize, id3::Error> {
    let tag = id3::Tag::read_from_path(path)?;
    let total: usize = tag.pictures().map(|x| x.data.len()).sum();
    Ok(total)
}

fn walk_dir(
    directory: &Path,
    prefix: &str,
    is_last: bool,
    is_root: bool,
    ignore_directories: &[String],
) -> io::Result<()> {
    let name = directory
        .file_name()
        .unwrap()
        .to_str()
        .unwrap_or("<unreadable directory name>");

    let directory_filter = |entry: &Entry| {
        if ignore_directories.is_empty() {
            return true;
        }
        if !entry.is_directory {
            return true;
        }
        !ignore_directories.contains(
            &entry
                .path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_string(),
        )
    };

    let files = fs::read_dir(directory)?;
    let mut entries: Vec<Entry> = files
        .par_bridge()
        .filter_map(Result::ok)
        .filter_map(Entry::from_file)
        .filter(|x| x.is_directory || x.size > 0)
        .filter(directory_filter)
        .collect();
    entries.sort();

    let direct_size = entries.iter().fold(0, |acc, x| acc + x.size);

    if !is_root {
        print!("{}", prefix);
        if is_last {
            print!("└── ");
        } else {
            print!("├── ");
        }
    }

    if direct_size > 0 {
        println!("{} ({})", name, filesize::FileSize(direct_size));
    } else {
        println!("{}", name);
    }

    let next_prefix = if is_root {
        "".to_string()
    } else if is_last {
        format!("{}    ", prefix)
    } else {
        format!("{}│   ", prefix)
    };

    let count = entries.len();
    for (i, entry) in entries.into_iter().enumerate() {
        let is_last_entry = i == count - 1;
        if entry.is_directory {
            walk_dir(
                &entry.path,
                &next_prefix,
                is_last_entry,
                false,
                ignore_directories,
            )?;
        } else {
            print!("{}", next_prefix);
            if is_last_entry {
                print!("└── ");
            } else {
                print!("├── ");
            }
            let file_name = entry.path.file_name().unwrap().to_string_lossy();
            println!("{} ({})", file_name, filesize::FileSize(entry.size));
        }
    }

    Ok(())
}

fn main() -> io::Result<()> {
    let cli = Cli::parse();
    if cli.directory.exists() {
        walk_dir(&cli.directory, "", true, true, &cli.ignore)?;
    }
    Ok(())
}
