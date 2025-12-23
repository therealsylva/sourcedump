#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use tempfile::TempDir;

    #[test]
    fn test_scanner_creation() {
        let temp_dir = TempDir::new().unwrap();
        let scanner = Scanner::new(
            temp_dir.path().to_path_buf(), 
            crate::config::Settings {
                config: crate::config::Config::default(),
                config_path: None,
            }
        );
        
        assert!(scanner.is_ok());
    }

    #[test]
    fn test_language_detection() {
        use crate::utils::language_detection::detect_language;
        
        assert_eq!(detect_language("rs"), Some("Rust".to_string()));
        assert_eq!(detect_language("py"), Some("Python".to_string()));
        assert_eq!(detect_language("js"), Some("JavaScript".to_string()));
        assert_eq!(detect_language("txt"), None); // Not in mapping
    }

    #[test]
    fn test_file_info_creation() {
        use crate::core::FileInfo;
        
        let path = PathBuf::from("/test/file.rs");
        let relative_path = PathBuf::from("file.rs");
        let language = Some("Rust".to_string());
        
        let file_info = FileInfo {
            path: path.clone(),
            relative_path: relative_path.clone(),
            language: language.clone(),
        };
        
        assert_eq!(file_info.path, path);
        assert_eq!(file_info.relative_path, relative_path);
        assert_eq!(file_info.language, language);
    }

    #[test]
    fn test_parse_file_size() {
        use crate::cli::args::parse_file_size;
        
        assert_eq!(parse_file_size("1024").unwrap(), 1024);
        assert_eq!(parse_file_size("1K").unwrap(), 1024);
        assert_eq!(parse_file_size("1M").unwrap(), 1024 * 1024);
        assert_eq!(parse_file_size("1G").unwrap(), 1024 * 1024 * 1024);
        
        assert!(parse_file_size("invalid").is_err());
    }
}