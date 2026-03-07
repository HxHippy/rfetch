use crate::config::Config;
use crate::sysinfo::SystemInfo;
use regex::Regex;

pub struct DataRedactor;

impl DataRedactor {
    pub fn redact_system_info(info: &SystemInfo, config: &Config) -> SystemInfo {
        SystemInfo {
            username: Self::redact_username(&info.username),
            os: info.os.clone(),
            kernel: Self::redact_kernel(&info.kernel),
            hostname: Self::redact_hostname(&info.hostname),
            uptime: info.uptime.clone(),
            cpu: Self::redact_cpu(&info.cpu, config.redact_cpu_model),
            memory: info.memory.clone(),
            storage: info.storage.clone(),
            shell: info.shell.clone(),
            desktop: info.desktop.clone(),
            wm: info.wm.clone(),
            terminal: info.terminal.clone(),
            resolution: info.resolution.clone(),
            architecture: info.architecture.clone(),
            init_system: info.init_system.clone(),
            security: info.security.clone(),
            gpu: info.gpu.clone(),
            temperature: info.temperature.clone(),
            network: Self::redact_network(&info.network),
            packages: info.packages.clone(),
        }
    }

    fn redact_username(username: &str) -> String {
        if username.len() <= 2 {
            return "*".repeat(username.len());
        }
        let chars: Vec<char> = username.chars().collect();
        let first = chars[0];
        let last = chars[chars.len() - 1];
        let middle_length = chars.len() - 2;
        format!("{}{}{}", first, "*".repeat(middle_length), last)
    }

    fn redact_hostname(hostname: &str) -> String {
        if hostname.len() <= 2 {
            return "*".repeat(hostname.len());
        }
        let chars: Vec<char> = hostname.chars().collect();
        let first = chars[0];
        let last = chars[chars.len() - 1];
        let middle_length = chars.len() - 2;
        format!("{}{}{}", first, "*".repeat(middle_length), last)
    }

    fn redact_kernel(kernel: &str) -> String {
        // Redact specific kernel version numbers (useful for exploit targeting)
        // Keep the general family (e.g., "6.x" instead of "6.19.6-arch1-1")
        if let Ok(re) = Regex::new(r"(\d+)\.\d+\.\d+.*") {
            if let Some(captures) = re.captures(kernel) {
                let major = &captures[1];
                return format!("{}.x.x", major);
            }
        }

        // For Darwin kernels
        if kernel.starts_with("Darwin ") {
            return "Darwin x.x.x".to_string();
        }

        kernel.to_string()
    }

    fn redact_cpu(cpu: &str, redact_model: bool) -> String {
        if !redact_model {
            return cpu.to_string();
        }

        // Extract and preserve core count
        let core_count = if let Ok(re) = Regex::new(r"\((\d+) cores?\)") {
            if let Some(captures) = re.captures(cpu) {
                format!("({} cores)", &captures[1])
            } else {
                String::new()
            }
        } else {
            String::new()
        };

        let mut redacted = cpu.to_string();

        let cpu_patterns = [
            (r"\bi[3579]-\d{4,}[A-Z]*\b", "iX-XXXX"),
            (r"\bRyzen\s+[3579]\s+\d{4}[A-Z]*\b", "Ryzen X XXXX"),
            (r"@\s*\d+\.\d+\s*GHz", "@ X.X GHz"),
            (r"\([^)]*cores?\)", ""),
        ];

        for (pattern, replacement) in &cpu_patterns {
            if let Ok(re) = Regex::new(pattern) {
                redacted = re.replace_all(&redacted, *replacement).to_string();
            }
        }

        redacted = redacted.split_whitespace().collect::<Vec<&str>>().join(" ");

        if !core_count.is_empty() {
            format!("{} {}", redacted.trim(), core_count)
        } else {
            redacted
        }
    }

    fn redact_network(network: &str) -> String {
        if network == "Unknown" {
            return network.to_string();
        }

        // Redact IP addresses and interface names
        if let Ok(re) = Regex::new(r"(\d+\.\d+\.\d+\.\d+)\s*\(([^)]+)\)") {
            if re.is_match(network) {
                return "XXX.XXX.XXX.XXX".to_string();
            }
        }

        // Redact bare IP addresses
        if let Ok(re) = Regex::new(r"\d+\.\d+\.\d+\.\d+") {
            if re.is_match(network) {
                return "XXX.XXX.XXX.XXX".to_string();
            }
        }

        // Redact interface names that could reveal hardware
        "Redacted".to_string()
    }

    pub fn get_redaction_notice() -> String {
        "Screenshot mode: Sensitive information redacted".to_string()
    }
}
