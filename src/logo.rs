use crate::ascii::AsciiArt;
use crate::config::Config as AppConfig;

pub struct LogoDisplay;

impl LogoDisplay {
    pub fn show_logo(os_name: &str, config: &AppConfig) -> Vec<String> {
        // Check for custom logo file path first
        if let Some(ref path) = config.custom_logo_path {
            if let Ok(contents) = std::fs::read_to_string(path) {
                let lines: Vec<String> = contents.lines().map(|l| l.to_string()).collect();
                if !lines.is_empty() {
                    return lines;
                }
            }
        }

        AsciiArt::get_logo(os_name)
    }
}
