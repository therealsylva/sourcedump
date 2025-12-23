use crate::config::Settings;
use crate::core::FileInfo;
use anyhow::Result;
use file_format::FileFormat;
use ignore::WalkBuilder;
use log;
use std::path::{Path, PathBuf};

pub struct Scanner {
    root_path: PathBuf,
    settings: Settings,
    overrides: ignore::overrides::Override,
}

impl Scanner {
    pub fn new(
        root_path: PathBuf,
        settings: Settings,
        includes: Vec<String>,
        excludes: Vec<String>
    ) -> Result<Self> {
        if !root_path.exists() {
            return Err(anyhow::anyhow!("Path does not exist: {}", root_path.display()));
        }

        let mut override_builder = ignore::overrides::OverrideBuilder::new(&root_path);

        for pattern in includes {
            override_builder.add(&format!("!{}", pattern))?;
        }
        for pattern in excludes {
            override_builder.add(&pattern)?;
        }

        let overrides = override_builder.build()?;

        Ok(Self {
            root_path,
            settings,
            overrides,
        })
    }

    pub async fn scan(&self) -> Result<Vec<FileInfo>> {
        let mut files = Vec::new();

        let walker = WalkBuilder::new(&self.root_path)
            .overrides(self.overrides.clone())
            .follow_links(false)
            .build();

        for entry in walker {
            match entry {
                Ok(entry) => {
                    let path = entry.path();

                    if path.is_dir() {
                        continue;
                    }

                    if let Err(_) = self.apply_filters(path) {
                        continue;
                    }

                    let language = self.detect_language(path).await;

                    let size_bytes = std::fs::metadata(path)
                        .map(|m| m.len())
                        .unwrap_or(0);

                    let relative_path = path
                        .strip_prefix(&self.root_path)
                        .unwrap_or(path)
                        .to_path_buf();

                    files.push(FileInfo {
                        path: path.to_path_buf(),
                        relative_path,
                        language,
                        size_bytes,
                    });
                }
                Err(err) => {
                    log::warn!("Error walking directory: {}", err);
                }
            }
        }

        Ok(files)
    }

    async fn detect_language(&self, path: &Path) -> String {
        let path = path.to_path_buf();
        tokio::task::spawn_blocking(move || {
            let format = FileFormat::from_file(&path).ok();

            if let Some(kind) = format {
                kind.media_type().to_string()
            } else {
                let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("txt");
                mime_guess::from_ext(ext).first_or_octet_stream().to_string()
            }
        })
        .await
        .unwrap_or_else(|_| "Unknown".to_string())
    }

    fn apply_filters(&self, path: &Path) -> Result<()> {
        if let Some(max_size) = self.settings.config.scan.max_file_size_bytes {
            let metadata = std::fs::metadata(path)?;
            if metadata.len() > max_size as u64 {
                return Err(anyhow::anyhow!("File too large"));
            }
        }
        Ok(())
    }
}