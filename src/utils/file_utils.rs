use std::fs::File;
use std::io::{BufReader, BufRead};
use std::path::Path;

pub fn count_lines(path: &Path) -> usize {
    if let Ok(file) = File::open(path) {
        let reader = BufReader::new(file);
        reader.lines().count()
    } else {
        0
    }
}

pub fn read_file_content(path: &Path) -> String {
    if let Ok(file) = File::open(path) {
        let reader = BufReader::new(file);
        reader.lines().collect::<Result<Vec<_>, _>>()
            .unwrap_or_else(|_| vec!["[Error reading file]".to_string()])
            .join("\n")
    } else {
        "[Error reading file]".to_string()
    }
}