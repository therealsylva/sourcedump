use std::path::PathBuf;

pub fn parse_path(path: &str) -> Result<PathBuf, std::io::Error> {
    let path = PathBuf::from(path);
    if path.is_absolute() {
        Ok(path)
    } else {
        Ok(std::env::current_dir()?.join(path))
    }
}

pub fn parse_file_size(size_str: &str) -> Result<usize, String> {
    let re = regex::Regex::new(r"^(\d+)(?:([KMGT])B)?$").unwrap();

    if let Some(caps) = re.captures(size_str) {
        let num: usize = caps[1].parse().unwrap();
        let suffix = caps.get(2).map(|m| m.as_str());

        let multiplier = match suffix {
            Some("K") => 1024,
            Some("M") => 1024 * 1024,
            Some("G") => 1024 * 1024 * 1024,
            Some("T") => 1024 * 1024 * 1024 * 1024,
            _ => 1,
        };

        Ok(num * multiplier)
    } else {
        Err(format!("Invalid file size format: {}", size_str))
    }
}