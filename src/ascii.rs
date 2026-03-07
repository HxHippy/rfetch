use crate::logo_config::LogoConfig;

pub struct AsciiArt;

// Built-in logo registry: (match_keywords, logo_data)
// Keywords are checked with os_name.contains(keyword)
// Order matters - first match wins, so put more specific matches first
const BUILTIN_LOGOS: &[(&[&str], &str)] = &[
    // More specific matches first
    (&["opensuse"], include_str!("logos/opensuse.txt")),
    (&["endeavour"], include_str!("logos/endeavour.txt")),
    (&["nixos"], include_str!("logos/nixos.txt")),
    (&["macos", "mac os", "darwin"], include_str!("logos/macos.txt")),
    (&["ubuntu"], include_str!("logos/ubuntu.txt")),
    (&["debian"], include_str!("logos/debian.txt")),
    (&["arch"], include_str!("logos/arch.txt")),
    (&["fedora"], include_str!("logos/fedora.txt")),
    (&["mint"], include_str!("logos/mint.txt")),
    (&["manjaro"], include_str!("logos/manjaro.txt")),
    (&["centos"], include_str!("logos/centos.txt")),
    (&["alpine"], include_str!("logos/alpine.txt")),
    (&["kali"], include_str!("logos/kali.txt")),
    (&["gentoo"], include_str!("logos/gentoo.txt")),
    (&["void"], include_str!("logos/void.txt")),
];

impl AsciiArt {
    pub fn get_logo(os_name: &str) -> Vec<String> {
        let os_lower = os_name.to_lowercase();

        // 1. Check user-defined logos in TOML config
        let config = LogoConfig::load();
        if let Some(custom_logo) = config.get_logo(&os_lower) {
            return custom_logo.lines.clone();
        }

        // 2. Check built-in logos via keyword matching
        for (keywords, logo_data) in BUILTIN_LOGOS {
            if keywords.iter().any(|kw| os_lower.contains(kw)) {
                return logo_data.lines().map(|l| l.to_string()).collect();
            }
        }

        // 3. Fallback to generic logo with hint
        let clean_os = os_lower
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == '_')
            .collect::<String>();

        Self::generic_logo_with_hint(&clean_os)
    }

    fn generic_logo() -> Vec<String> {
        vec![
            "        #####".to_string(),
            "       #######".to_string(),
            "       ##O#O##".to_string(),
            "       #VVVVV#".to_string(),
            "     ##  VVV  ##".to_string(),
            "    #          ##".to_string(),
            "   #            ##".to_string(),
            "  #              ##".to_string(),
            "  #               ##".to_string(),
            "  ##             ###".to_string(),
            "  ###           ####".to_string(),
            "   ###         #####".to_string(),
            "   ####      ######".to_string(),
            "    #####  #######".to_string(),
            "     ############".to_string(),
            "      ##########".to_string(),
            "        ######".to_string(),
            "         ###".to_string(),
        ]
    }

    fn generic_logo_with_hint(clean_os_name: &str) -> Vec<String> {
        let mut logo = Self::generic_logo();

        if !clean_os_name.is_empty() && clean_os_name != "unknown" {
            logo.push(String::new());
            logo.push("# Create a custom logo with:".to_string());
            logo.push("# hxfetch --ascii-maker".to_string());
            logo.push(format!("# Use '{}' as OS name", clean_os_name));
        }

        logo
    }
}
