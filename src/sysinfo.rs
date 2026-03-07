use crate::config::Config;
use crate::security::SecurityInfo;
use std::fs;
use std::process::Command;
use sysinfo::System;

#[derive(Debug, Clone)]
pub struct SystemInfo {
    pub username: String,
    pub os: String,
    pub kernel: String,
    pub hostname: String,
    pub uptime: String,
    pub cpu: String,
    pub memory: String,
    pub storage: String,
    pub shell: String,
    pub desktop: String,
    pub wm: String,
    pub terminal: String,
    pub resolution: String,
    pub architecture: String,
    pub init_system: String,
    pub security: SecurityInfo,
    pub gpu: String,
    pub temperature: String,
    pub network: String,
    pub packages: String,
}

impl SystemInfo {
    pub fn new(config: &Config) -> Self {
        let mut sys = System::new();

        // Selective refresh - only gather what's needed
        if config.show_cpu {
            sys.refresh_cpu_all();
        }
        if config.show_memory {
            sys.refresh_memory();
        }

        Self {
            // Always collected (needed for title)
            username: Self::get_username(),
            os: Self::get_os_info(),
            hostname: Self::get_hostname(),
            architecture: Self::get_architecture(),

            // Conditionally collected
            kernel: if config.show_kernel {
                Self::get_kernel_version()
            } else {
                "Unknown".into()
            },
            uptime: if config.show_uptime {
                Self::get_uptime()
            } else {
                "Unknown".into()
            },
            cpu: if config.show_cpu {
                Self::get_cpu_info(&sys)
            } else {
                "Unknown".into()
            },
            memory: if config.show_memory {
                Self::get_memory_info(&sys)
            } else {
                "Unknown".into()
            },
            storage: if config.show_storage {
                Self::get_storage_info()
            } else {
                "Unknown".into()
            },
            shell: if config.show_shell {
                Self::get_shell()
            } else {
                "Unknown".into()
            },
            desktop: if config.show_desktop {
                Self::get_desktop_environment()
            } else {
                "Unknown".into()
            },
            wm: if config.show_wm {
                Self::get_window_manager()
            } else {
                "Unknown".into()
            },
            terminal: if config.show_terminal {
                Self::get_terminal()
            } else {
                "Unknown".into()
            },
            resolution: if config.show_resolution {
                Self::get_resolution()
            } else {
                "Unknown".into()
            },
            init_system: if config.show_init_system {
                Self::get_init_system()
            } else {
                "Unknown".into()
            },
            security: if config.show_security {
                SecurityInfo::new()
            } else {
                SecurityInfo::empty()
            },
            gpu: if config.show_gpu {
                Self::get_gpu_info()
            } else {
                "Unknown".into()
            },
            temperature: if config.show_temperature {
                Self::get_temperature()
            } else {
                "Unknown".into()
            },
            network: if config.show_network {
                Self::get_network_info()
            } else {
                "Unknown".into()
            },
            packages: if config.show_packages {
                Self::get_package_count()
            } else {
                "Unknown".into()
            },
        }
    }

    fn get_username() -> String {
        std::env::var("USER")
            .or_else(|_| std::env::var("LOGNAME"))
            .unwrap_or_else(|_| {
                // Fallback: read from /etc/passwd via uid
                if let Ok(output) = Command::new("id").arg("-un").output() {
                    if output.status.success() {
                        return String::from_utf8_lossy(&output.stdout).trim().to_string();
                    }
                }
                "Unknown".to_string()
            })
    }

    fn get_os_info() -> String {
        // Check for OS environment variable override first
        if let Ok(os_override) = std::env::var("OS") {
            return os_override;
        }

        match std::env::consts::OS {
            "linux" => Self::get_linux_os_info(),
            "macos" => Self::get_macos_os_info(),
            _ => std::env::consts::OS.to_string(),
        }
    }

    fn get_linux_os_info() -> String {
        if let Ok(contents) = fs::read_to_string("/etc/os-release") {
            for line in contents.lines() {
                if line.starts_with("PRETTY_NAME=") {
                    return line
                        .split('=')
                        .nth(1)
                        .unwrap_or("Unknown")
                        .trim_matches('"')
                        .to_string();
                }
            }
        }
        "Linux".to_string()
    }

    fn get_macos_os_info() -> String {
        if let Ok(output) = Command::new("sw_vers").arg("-productName").output() {
            if let Ok(product) = String::from_utf8(output.stdout) {
                if let Ok(version_output) = Command::new("sw_vers").arg("-productVersion").output()
                {
                    if let Ok(version) = String::from_utf8(version_output.stdout) {
                        return format!("{} {}", product.trim(), version.trim());
                    }
                }
                return product.trim().to_string();
            }
        }
        "macOS".to_string()
    }

    fn get_kernel_version() -> String {
        match std::env::consts::OS {
            "linux" => {
                if let Ok(contents) = fs::read_to_string("/proc/version") {
                    if let Some(version) = contents.split_whitespace().nth(2) {
                        return version.to_string();
                    }
                }
                "Unknown".to_string()
            }
            "macos" => {
                if let Ok(output) = Command::new("uname").arg("-r").output() {
                    if let Ok(version) = String::from_utf8(output.stdout) {
                        return format!("Darwin {}", version.trim());
                    }
                }
                "Unknown".to_string()
            }
            _ => "Unknown".to_string(),
        }
    }

    fn get_hostname() -> String {
        if let Ok(hostname) = fs::read_to_string("/etc/hostname") {
            return hostname.trim().to_string();
        }
        if let Ok(output) = Command::new("hostname").output() {
            if output.status.success() {
                return String::from_utf8_lossy(&output.stdout).trim().to_string();
            }
        }
        "Unknown".to_string()
    }

    fn get_uptime() -> String {
        let uptime_seconds = System::uptime();
        let days = uptime_seconds / 86400;
        let hours = (uptime_seconds % 86400) / 3600;
        let minutes = (uptime_seconds % 3600) / 60;

        if days > 0 {
            format!("{} days, {} hours, {} minutes", days, hours, minutes)
        } else if hours > 0 {
            format!("{} hours, {} minutes", hours, minutes)
        } else {
            format!("{} minutes", minutes)
        }
    }

    fn get_cpu_info(sys: &System) -> String {
        if let Some(cpu) = sys.cpus().first() {
            let cpu_name = cpu.brand().trim();
            let cpu_count = sys.cpus().len();
            format!("{} ({} cores)", cpu_name, cpu_count)
        } else {
            "Unknown".to_string()
        }
    }

    fn get_memory_info(sys: &System) -> String {
        let total_memory = sys.total_memory();
        let used_memory = sys.used_memory();
        let total_gb = total_memory as f64 / 1024.0 / 1024.0 / 1024.0;
        let used_gb = used_memory as f64 / 1024.0 / 1024.0 / 1024.0;

        format!("{:.1} GB / {:.1} GB", used_gb, total_gb)
    }

    fn get_storage_info() -> String {
        use sysinfo::Disks;
        let disks = Disks::new_with_refreshed_list();

        let mut total_space = 0u64;
        let mut total_used = 0u64;
        let mut disk_count = 0;

        for disk in disks.iter() {
            let mount_point = disk.mount_point().to_str().unwrap_or("");
            let fs_type = disk.file_system().to_str().unwrap_or("");

            if mount_point.starts_with("/proc")
                || mount_point.starts_with("/sys")
                || mount_point.starts_with("/dev")
                || mount_point.starts_with("/run")
                || mount_point.starts_with("/tmp")
                || fs_type == "tmpfs"
                || fs_type == "devtmpfs"
                || fs_type == "sysfs"
                || fs_type == "proc"
                || disk.total_space() == 0
            {
                continue;
            }

            total_space += disk.total_space();
            total_used += disk.total_space() - disk.available_space();
            disk_count += 1;
        }

        if disk_count > 0 {
            let total_gb = total_space as f64 / 1024.0 / 1024.0 / 1024.0;
            let used_gb = total_used as f64 / 1024.0 / 1024.0 / 1024.0;

            if disk_count == 1 {
                format!("{:.1} GB / {:.1} GB", used_gb, total_gb)
            } else {
                format!(
                    "{:.1} GB / {:.1} GB ({} drives)",
                    used_gb, total_gb, disk_count
                )
            }
        } else {
            "Unknown".to_string()
        }
    }

    fn get_shell() -> String {
        std::env::var("SHELL")
            .unwrap_or_else(|_| "Unknown".to_string())
            .split('/')
            .next_back()
            .unwrap_or("Unknown")
            .to_string()
    }

    fn get_desktop_environment() -> String {
        let de_vars = [
            "XDG_CURRENT_DESKTOP",
            "DESKTOP_SESSION",
            "GNOME_DESKTOP_SESSION_ID",
        ];

        for var in &de_vars {
            if let Ok(value) = std::env::var(var) {
                if !value.is_empty() {
                    return value;
                }
            }
        }

        "Unknown".to_string()
    }

    fn get_window_manager() -> String {
        // Hyprland
        if std::env::var("HYPRLAND_INSTANCE_SIGNATURE").is_ok() {
            return "Hyprland".to_string();
        }

        // Sway
        if std::env::var("SWAYSOCK").is_ok() {
            return "Sway".to_string();
        }

        // i3
        if std::env::var("I3SOCK").is_ok() {
            return "i3".to_string();
        }

        // Try wmctrl (X11)
        if let Ok(output) = Command::new("wmctrl").args(["-m"]).output() {
            if output.status.success() {
                let wmctrl_output = String::from_utf8_lossy(&output.stdout);
                for line in wmctrl_output.lines() {
                    if line.starts_with("Name:") {
                        if let Some(name) = line.split(':').nth(1) {
                            let name = name.trim();
                            if !name.is_empty() && name != "N/A" {
                                return name.to_string();
                            }
                        }
                    }
                }
            }
        }

        // Try xprop for X11
        if let Ok(output) = Command::new("xprop")
            .args(["-root", "_NET_WM_NAME"])
            .output()
        {
            if output.status.success() {
                let xprop_output = String::from_utf8_lossy(&output.stdout);
                if let Some(name) = xprop_output.split('"').nth(1) {
                    return name.to_string();
                }
            }
        }

        "Unknown".to_string()
    }

    fn get_terminal() -> String {
        // Check specific terminal environment variables (most reliable)
        if let Ok(term_program) = std::env::var("TERM_PROGRAM") {
            if !term_program.is_empty() {
                return term_program;
            }
        }

        // Known terminal-specific env vars
        let terminal_env_checks = [
            ("KITTY_WINDOW_ID", "kitty"),
            ("ALACRITTY_SOCKET", "Alacritty"),
            ("ALACRITTY_LOG", "Alacritty"),
            ("WEZTERM_EXECUTABLE", "WezTerm"),
            ("WT_SESSION", "Windows Terminal"),
            ("GNOME_TERMINAL_SCREEN", "GNOME Terminal"),
            ("KONSOLE_VERSION", "Konsole"),
            ("TILIX_ID", "Tilix"),
        ];

        for (var, name) in &terminal_env_checks {
            if std::env::var(var).is_ok() {
                return name.to_string();
            }
        }

        // Try to detect from parent process tree
        if let Some(terminal) = Self::detect_terminal_from_process() {
            return terminal;
        }

        // Fallback to TERM
        std::env::var("TERM").unwrap_or_else(|_| "Unknown".to_string())
    }

    fn detect_terminal_from_process() -> Option<String> {
        let known_terminals = [
            "kitty",
            "alacritty",
            "wezterm-gui",
            "wezterm",
            "foot",
            "st",
            "urxvt",
            "rxvt",
            "xterm",
            "gnome-terminal-",
            "konsole",
            "tilix",
            "terminator",
            "xfce4-terminal",
            "mate-terminal",
            "lxterminal",
            "sakura",
            "terminology",
            "cool-retro-term",
            "ghostty",
        ];

        let mut pid = std::process::id();
        for _ in 0..10 {
            let status = fs::read_to_string(format!("/proc/{}/status", pid)).ok()?;
            let ppid: u32 = status
                .lines()
                .find(|l| l.starts_with("PPid:"))
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|s| s.parse().ok())?;

            if ppid <= 1 {
                break;
            }

            let comm = fs::read_to_string(format!("/proc/{}/comm", ppid)).ok()?;
            let name = comm.trim().to_lowercase();

            for terminal in &known_terminals {
                if name == *terminal || name.starts_with(terminal) {
                    return Some(comm.trim().to_string());
                }
            }

            pid = ppid;
        }

        None
    }

    fn get_resolution() -> String {
        let mut resolutions = Vec::new();

        // Try xrandr (works on X11 and XWayland)
        if let Ok(output) = Command::new("xrandr").args(["--current"]).output() {
            if output.status.success() {
                let xrandr = String::from_utf8_lossy(&output.stdout);
                for line in xrandr.lines() {
                    if line.contains(" connected") {
                        for word in line.split_whitespace() {
                            if word.contains('x')
                                && word
                                    .chars()
                                    .next()
                                    .is_some_and(|c| c.is_ascii_digit())
                            {
                                if let Some(res) = word.split('+').next() {
                                    if res.contains('x') {
                                        resolutions.push(res.to_string());
                                    }
                                }
                            }
                        }
                    }
                }
                if !resolutions.is_empty() {
                    return resolutions.join(", ");
                }
            }
        }

        // Try hyprctl for Hyprland
        if let Ok(output) = Command::new("hyprctl").args(["monitors"]).output() {
            if output.status.success() {
                let monitors = String::from_utf8_lossy(&output.stdout);
                for line in monitors.lines() {
                    let trimmed = line.trim();
                    // Format: "2560x1440@144.00000 at 0x0"
                    if trimmed.contains('x') && trimmed.contains('@') {
                        if let Some(res) = trimmed.split('@').next() {
                            let res = res.trim();
                            if res.contains('x')
                                && res
                                    .chars()
                                    .next()
                                    .is_some_and(|c| c.is_ascii_digit())
                            {
                                resolutions.push(res.to_string());
                            }
                        }
                    }
                }
                if !resolutions.is_empty() {
                    return resolutions.join(", ");
                }
            }
        }

        // Try swaymsg for Sway
        if let Ok(output) = Command::new("swaymsg")
            .args(["-t", "get_outputs"])
            .output()
        {
            if output.status.success() {
                let sway_output = String::from_utf8_lossy(&output.stdout);
                for line in sway_output.lines() {
                    let trimmed = line.trim();
                    if trimmed.contains("Current mode:") {
                        if let Some(mode_part) = trimmed.split("Current mode:").nth(1) {
                            let mode = mode_part.trim();
                            if let Some(res) = mode.split(" @").next().or_else(|| mode.split('@').next()) {
                                resolutions.push(res.trim().to_string());
                            }
                        }
                    }
                }
                if !resolutions.is_empty() {
                    return resolutions.join(", ");
                }
            }
        }

        // Try wlr-randr for generic wlroots compositors
        if let Ok(output) = Command::new("wlr-randr").output() {
            if output.status.success() {
                let wlr_output = String::from_utf8_lossy(&output.stdout);
                for line in wlr_output.lines() {
                    let trimmed = line.trim();
                    if trimmed.contains("current") && trimmed.contains("px") {
                        // Format: "2560x1440 px, 144.000000 Hz (current)"
                        if let Some(res) = trimmed.split(" px").next() {
                            resolutions.push(res.trim().to_string());
                        }
                    }
                }
                if !resolutions.is_empty() {
                    return resolutions.join(", ");
                }
            }
        }

        "Unknown".to_string()
    }

    fn get_architecture() -> String {
        std::env::consts::ARCH.to_string()
    }

    fn get_init_system() -> String {
        // Check PID 1 comm
        if let Ok(comm) = fs::read_to_string("/proc/1/comm") {
            let init_name = comm.trim();
            match init_name {
                "systemd" => return "systemd".to_string(),
                "init" => {
                    // Could be sysvinit or OpenRC - check further
                    if fs::metadata("/run/openrc").is_ok() {
                        return "OpenRC".to_string();
                    }
                    return "SysVinit".to_string();
                }
                "openrc-init" => return "OpenRC".to_string(),
                "runit" => return "runit".to_string(),
                "s6-svscan" => return "s6".to_string(),
                "dinit" => return "dinit".to_string(),
                _ => return init_name.to_string(),
            }
        }

        // Fallback checks
        if fs::metadata("/run/systemd/system").is_ok() {
            return "systemd".to_string();
        }
        if fs::metadata("/run/openrc").is_ok() {
            return "OpenRC".to_string();
        }

        "Unknown".to_string()
    }

    fn get_gpu_info() -> String {
        // Try NVIDIA first (most specific)
        if let Ok(output) = Command::new("nvidia-smi")
            .args(["--query-gpu=name", "--format=csv,noheader,nounits"])
            .output()
        {
            if output.status.success() {
                let nvidia_output = String::from_utf8_lossy(&output.stdout);
                if let Some(gpu_name) = nvidia_output.lines().next() {
                    let gpu_name = gpu_name.trim();
                    if !gpu_name.is_empty() {
                        if gpu_name.to_lowercase().starts_with("nvidia") {
                            return gpu_name.to_string();
                        }
                        return format!("NVIDIA {}", gpu_name);
                    }
                }
            }
        }

        // Try AMD GPU detection
        if let Ok(output) = Command::new("rocm-smi")
            .args(["--showproductname"])
            .output()
        {
            if output.status.success() {
                let amd_output = String::from_utf8_lossy(&output.stdout);
                for line in amd_output.lines() {
                    if line.contains("Card series:") || line.contains("Card model:") {
                        if let Some(model) = line.split(':').nth(1) {
                            return format!("AMD {}", model.trim());
                        }
                    }
                }
            }
        }

        // Try lspci for comprehensive GPU detection
        if let Ok(output) = Command::new("lspci").output() {
            let lspci_output = String::from_utf8_lossy(&output.stdout);
            for line in lspci_output.lines() {
                let lower_line = line.to_lowercase();
                if lower_line.contains("vga")
                    || lower_line.contains("3d")
                    || lower_line.contains("display")
                {
                    if let Some(gpu_part) = line.split(": ").nth(1) {
                        let gpu_info = gpu_part.to_string();

                        if lower_line.contains("nvidia")
                            || gpu_info.to_lowercase().contains("geforce")
                            || gpu_info.to_lowercase().contains("quadro")
                            || gpu_info.to_lowercase().contains("tesla")
                        {
                            return Self::parse_nvidia_gpu(&gpu_info);
                        } else if lower_line.contains("amd")
                            || lower_line.contains("radeon")
                            || gpu_info.to_lowercase().contains("radeon")
                        {
                            return Self::parse_amd_gpu(&gpu_info);
                        } else if lower_line.contains("intel") {
                            return Self::parse_intel_gpu(&gpu_info);
                        }

                        return gpu_info;
                    }
                }
            }
        }

        // Try glxinfo for OpenGL renderer info
        if let Ok(output) = Command::new("glxinfo").args(["-B"]).output() {
            let glx_output = String::from_utf8_lossy(&output.stdout);
            for line in glx_output.lines() {
                if line.trim().starts_with("OpenGL renderer string:") {
                    if let Some(renderer) = line.split(": ").nth(1) {
                        let renderer_info = renderer.trim();

                        if renderer_info.to_lowercase().contains("nvidia")
                            || renderer_info.to_lowercase().contains("geforce")
                        {
                            return Self::parse_nvidia_gpu(renderer_info);
                        } else if renderer_info.to_lowercase().contains("amd")
                            || renderer_info.to_lowercase().contains("radeon")
                        {
                            return Self::parse_amd_gpu(renderer_info);
                        }

                        return renderer_info.to_string();
                    }
                }
            }
        }

        // macOS GPU detection
        if std::env::consts::OS == "macos" {
            if let Ok(output) = Command::new("system_profiler")
                .args(["SPDisplaysDataType"])
                .output()
            {
                let gpu_output = String::from_utf8_lossy(&output.stdout);
                for line in gpu_output.lines() {
                    if line.trim().starts_with("Chipset Model:") {
                        if let Some(model) = line.split(':').nth(1) {
                            return model.trim().to_string();
                        }
                    }
                }
            }
        }

        "Unknown".to_string()
    }

    fn parse_nvidia_gpu(gpu_info: &str) -> String {
        let mut name = gpu_info.to_string();

        name = name.replace("NVIDIA Corporation", "NVIDIA");
        name = name.replace(['[', ']'], "");
        name = name.split_whitespace().collect::<Vec<&str>>().join(" ");

        if !name.starts_with("NVIDIA")
            && (name.contains("GeForce")
                || name.contains("GTX")
                || name.contains("RTX")
                || name.contains("Quadro")
                || name.contains("Tesla"))
        {
            format!("NVIDIA {}", name)
        } else {
            name
        }
    }

    fn parse_amd_gpu(gpu_info: &str) -> String {
        let mut name = gpu_info.to_string();

        name = name.replace("Advanced Micro Devices", "AMD");
        name = name.replace("ATI Technologies Inc", "AMD");
        name = name.replace("[AMD/ATI]", "AMD");
        name = name.replace(['[', ']'], "");
        name = name.split_whitespace().collect::<Vec<&str>>().join(" ");

        if !name.starts_with("AMD") && name.contains("Radeon") {
            format!("AMD {}", name)
        } else {
            name
        }
    }

    fn parse_intel_gpu(gpu_info: &str) -> String {
        let mut name = gpu_info.to_string();

        name = name.replace("Intel Corporation", "Intel");
        name = name.replace(['[', ']'], "");
        name = name.split_whitespace().collect::<Vec<&str>>().join(" ");

        if !name.starts_with("Intel") {
            format!("Intel {}", name)
        } else {
            name
        }
    }

    fn get_temperature() -> String {
        let temp_paths = [
            "/sys/class/thermal/thermal_zone0/temp",
            "/sys/class/thermal/thermal_zone1/temp",
        ];

        for path in &temp_paths {
            if let Ok(contents) = fs::read_to_string(path) {
                if let Ok(temp_millicelsius) = contents.trim().parse::<i32>() {
                    let temp_celsius = temp_millicelsius / 1000;
                    if temp_celsius > 0 && temp_celsius < 150 {
                        return format!("{}C", temp_celsius);
                    }
                }
            }
        }

        // Try sensors command
        if let Ok(output) = Command::new("sensors").output() {
            let sensors_output = String::from_utf8_lossy(&output.stdout);
            for line in sensors_output.lines() {
                if line.contains("Core 0") || line.contains("temp1") {
                    if let Some(temp_part) = line.split('+').nth(1) {
                        if let Some(temp) = temp_part.split("C").next() {
                            let temp = temp.trim().trim_end_matches('°');
                            return format!("{}C", temp);
                        }
                    }
                }
            }
        }

        "Unknown".to_string()
    }

    fn get_network_info() -> String {
        // Get network interface info
        if let Ok(output) = Command::new("ip")
            .args(["route", "show", "default"])
            .output()
        {
            let route_output = String::from_utf8_lossy(&output.stdout);
            if let Some(line) = route_output.lines().next() {
                if let Some(dev_part) = line.split("dev ").nth(1) {
                    if let Some(interface) = dev_part.split_whitespace().next() {
                        // Get IP address for this interface
                        if let Ok(ip_output) = Command::new("ip")
                            .args(["addr", "show", interface])
                            .output()
                        {
                            let ip_info = String::from_utf8_lossy(&ip_output.stdout);
                            for ip_line in ip_info.lines() {
                                if ip_line.trim().starts_with("inet ")
                                    && !ip_line.contains("127.0.0.1")
                                {
                                    if let Some(ip_part) = ip_line.trim().split("inet ").nth(1) {
                                        if let Some(ip) = ip_part.split('/').next() {
                                            return format!("{} ({})", ip.trim(), interface);
                                        }
                                    }
                                }
                            }
                        }
                        return interface.to_string();
                    }
                }
            }
        }

        "Unknown".to_string()
    }

    fn get_package_count() -> String {
        let mut counts: Vec<String> = Vec::new();

        // pacman (Arch-based)
        if let Ok(output) = Command::new("pacman").args(["-Q"]).output() {
            if output.status.success() {
                let count = String::from_utf8_lossy(&output.stdout)
                    .lines()
                    .filter(|l| !l.trim().is_empty())
                    .count();
                if count > 0 {
                    counts.push(format!("{} (pacman)", count));
                }
            }
        }

        // dpkg (Debian/Ubuntu-based)
        if counts.is_empty() {
            if let Ok(output) = Command::new("dpkg-query")
                .args(["-f", ".\n", "-W"])
                .output()
            {
                if output.status.success() {
                    let count = String::from_utf8_lossy(&output.stdout)
                        .lines()
                        .filter(|l| !l.trim().is_empty())
                        .count();
                    if count > 0 {
                        counts.push(format!("{} (dpkg)", count));
                    }
                }
            }
        }

        // rpm (RHEL/Fedora-based)
        if counts.is_empty() {
            if let Ok(output) = Command::new("rpm").args(["-qa"]).output() {
                if output.status.success() {
                    let count = String::from_utf8_lossy(&output.stdout)
                        .lines()
                        .filter(|l| !l.trim().is_empty())
                        .count();
                    if count > 0 {
                        counts.push(format!("{} (rpm)", count));
                    }
                }
            }
        }

        // xbps (Void Linux)
        if counts.is_empty() {
            if let Ok(output) = Command::new("xbps-query").args(["-l"]).output() {
                if output.status.success() {
                    let count = String::from_utf8_lossy(&output.stdout)
                        .lines()
                        .filter(|l| !l.trim().is_empty())
                        .count();
                    if count > 0 {
                        counts.push(format!("{} (xbps)", count));
                    }
                }
            }
        }

        // brew (macOS/Linuxbrew)
        if counts.is_empty() {
            if let Ok(output) = Command::new("brew").args(["list"]).output() {
                if output.status.success() {
                    let count = String::from_utf8_lossy(&output.stdout)
                        .lines()
                        .filter(|l| !l.trim().is_empty())
                        .count();
                    if count > 0 {
                        counts.push(format!("{} (brew)", count));
                    }
                }
            }
        }

        // pkg (FreeBSD)
        if counts.is_empty() {
            if let Ok(output) = Command::new("pkg").args(["info"]).output() {
                if output.status.success() {
                    let count = String::from_utf8_lossy(&output.stdout)
                        .lines()
                        .filter(|l| !l.trim().is_empty())
                        .count();
                    if count > 0 {
                        counts.push(format!("{} (pkg)", count));
                    }
                }
            }
        }

        // Supplemental package managers (always check, add to total)

        // flatpak
        if let Ok(output) = Command::new("flatpak").args(["list"]).output() {
            if output.status.success() {
                let count = String::from_utf8_lossy(&output.stdout)
                    .lines()
                    .filter(|l| !l.trim().is_empty())
                    .count();
                if count > 0 {
                    counts.push(format!("{} (flatpak)", count));
                }
            }
        }

        // snap
        if let Ok(output) = Command::new("snap").args(["list"]).output() {
            if output.status.success() {
                let count = String::from_utf8_lossy(&output.stdout)
                    .lines()
                    .filter(|l| !l.trim().is_empty())
                    .count()
                    .saturating_sub(1); // Header line
                if count > 0 {
                    counts.push(format!("{} (snap)", count));
                }
            }
        }

        if counts.is_empty() {
            "Unknown".to_string()
        } else {
            counts.join(", ")
        }
    }
}
