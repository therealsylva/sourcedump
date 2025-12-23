use crate::core::{FileInfo, OutputFormat};
use anyhow::Result;
use chrono::Utc;
use log;
use serde::Serialize;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::PathBuf;

#[derive(Serialize)]
struct JsonEntry {
    path: String,
    language: String,
    size_bytes: u64,
    content: String,
}

pub struct Dumper {
    format: OutputFormat,
}

impl Dumper {
    pub fn new(format: OutputFormat) -> Self {
        Self { format }
    }

    pub async fn dump(&self, files: Vec<FileInfo>, output_path: Option<PathBuf>) -> Result<()> {
        match output_path {
            Some(path) => {
                let file = File::create(&path)?;
                let writer = BufWriter::new(file);
                self.write_files(files, writer)?;
                log::info!("Output written to: {}", path.display());
                println!("Output written to: {}", path.display());
            }
            None => {
                let stdout = std::io::stdout();
                let writer = BufWriter::new(stdout.lock());
                self.write_files(files, writer)?;
            }
        }
        Ok(())
    }

    fn write_files<W: Write>(&self, files: Vec<FileInfo>, mut writer: W) -> Result<()> {
        match self.format {
            OutputFormat::Json => self.write_json(files, &mut writer),
            OutputFormat::Markdown => self.write_markdown(files, &mut writer),
            OutputFormat::Text => self.write_text(files, &mut writer),
        }
    }

    fn write_json<W: Write>(&self, files: Vec<FileInfo>, writer: &mut W) -> Result<()> {
        let mut entries = Vec::new();

        for file_info in &files {
            let content = self.read_file_content(&file_info.path)?;
            entries.push(JsonEntry {
                path: file_info.relative_path.display().to_string(),
                language: file_info.language.clone(),
                size_bytes: file_info.size_bytes,
                content,
            });
        }

        serde_json::to_writer_pretty(writer, &entries)?;
        Ok(())
    }

    fn write_markdown<W: Write>(&self, files: Vec<FileInfo>, writer: &mut W) -> Result<()> {
        writeln!(writer, "# Sourcedump")?;
        writeln!(writer, "**Generated:** {}\n", Utc::now().format("%Y-%m-%d %H:%M:%S UTC"))?;
        writeln!(writer, "---\n")?;

        for file_info in &files {
            writeln!(writer, "## File: `{}`", file_info.relative_path.display())?;
            writeln!(writer, "* **Language:** {}", file_info.language)?;
            writeln!(writer, "* **Size:** {} bytes\n", file_info.size_bytes)?;

            writeln!(writer, "```{}", self.clean_lang_for_md(&file_info.language))?;
            let content = self.read_file_content(&file_info.path)?;
            writeln!(writer, "{}", content)?;
            writeln!(writer, "```")?;
            writeln!(writer)?;
        }
        Ok(())
    }

    fn write_text<W: Write>(&self, files: Vec<FileInfo>, writer: &mut W) -> Result<()> {
        writeln!(writer, "╔═══════════════════════════════════════════════════════════════════════════╗")?;
        writeln!(writer, "║                        SOURCEDUMP SOURCE CODE DUMP                         ║")?;
        writeln!(writer, "║                                                                            ║")?;
        writeln!(writer, "║  Generated: {}                                                         ║", Utc::now().format("%Y-%m-%d %H:%M:%S UTC"))?;
        writeln!(writer, "║  Total Files: {}                                                              ║", files.len())?;
        writeln!(writer, "╚═══════════════════════════════════════════════════════════════════════════╝")?;
        writeln!(writer)?;
        writeln!(writer, "═════════════════════════════════════════════════════════════════════════════")?;
        writeln!(writer, "SOURCE CODE FILES")?;
        writeln!(writer, "═════════════════════════════════════════════════════════════════════════════")?;
        writeln!(writer)?;

        for (i, file_info) in files.iter().enumerate() {
            writeln!(writer, "═════════════════════════════════════════════════════════════════════════════")?;
            writeln!(writer, "FILE #{:03}: {}", i + 1, file_info.relative_path.display())?;
            writeln!(writer, "Language: {}", file_info.language)?;
            writeln!(writer, "═════════════════════════════════════════════════════════════════════════════")?;

            match self.read_file_content(&file_info.path) {
                Ok(content) => {
                    writeln!(writer, "{}", content)?;
                }
                Err(e) => {
                    writeln!(writer, "[Error reading file: {}]", e)?;
                }
            }
            writeln!(writer)?;
        }

        writeln!(writer, "═════════════════════════════════════════════════════════════════════════════")?;
        writeln!(writer, "End of Sourcedump Report")?;
        writeln!(writer, "═════════════════════════════════════════════════════════════════════════════")?;

        Ok(())
    }

    fn read_file_content(&self, path: &PathBuf) -> Result<String> {
        std::fs::read_to_string(path)
            .map_err(|e| anyhow::anyhow!("Failed to read {}: {}", path.display(), e))
    }

    fn clean_lang_for_md<'a>(&self, mime: &'a str) -> &'a str {
        if mime.starts_with("text/x-") {
            &mime[7..]
        } else if mime.starts_with("text/") {
            &mime[5..]
        } else if mime.starts_with("application/") {
            &mime[12..]
        } else {
            "text"
        }
    }
}