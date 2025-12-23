impl crate::cli::Cli {
    pub fn validate(&self) -> anyhow::Result<()> {
        match &self.command {
            crate::cli::Commands::Scan { path, output, .. } => {
                if let Some(p) = path {
                    if !p.exists() {
                        return Err(anyhow::anyhow!("Path does not exist: {}", p.display()));
                    }
                }
                
                if let Some(o) = output {
                    if let Some(parent) = o.parent() {
                        if !parent.exists() {
                            return Err(anyhow::anyhow!("Output directory does not exist: {}", parent.display()));
                        }
                    }
                }
            }
            crate::cli::Commands::Config { .. } => {
            }
        }
        
        Ok(())
    }
}