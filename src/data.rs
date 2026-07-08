use std::collections::HashMap;

/// =========================
/// Models
/// =========================

#[derive(Clone, Debug)]
pub struct Package {
    pub name: String,
    pub manager: String,
    pub description: String,
}

#[derive(Clone, Debug)]
pub struct Group {
    pub name: String,
    pub packages: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct OptionItem {
    pub name: String,
    pub enabled: bool,
}

/// =========================
/// Default Groups
/// =========================

pub fn default_groups() -> HashMap<String, Group> {
    HashMap::from([
        (
            "Development".into(),
            Group {
                name: "Development".into(),
                packages: vec![
                    "git".into(),
                    "neovim".into(),
                    "gcc".into(),
                    "clang".into(),
                    "cmake".into(),
                    "gdb".into(),
                    "rustup".into(),
                    "cargo".into(),
                ],
            },
        ),
        (
            "Cybersecurity".into(),
            Group {
                name: "Cybersecurity".into(),
                packages: vec![
                    "nmap".into(),
                    "wireshark".into(),
                    "burpsuite".into(),
                    "john".into(),
                    "hydra".into(),
                ],
            },
        ),
        (
            "Minimal".into(),
            Group {
                name: "Minimal".into(),
                packages: vec![
                    "git".into(),
                    "curl".into(),
                    "wget".into(),
                    "tmux".into(),
                    "zsh".into(),
                ],
            },
        ),
        (
            "Desktop".into(),
            Group {
                name: "Desktop".into(),
                packages: vec![
                    "kitty".into(),
                    "hyprland".into(),
                    "waybar".into(),
                    "wofi".into(),
                    "thunar".into(),
                ],
            },
        ),
        (
            "WSL".into(),
            Group {
                name: "WSL".into(),
                packages: vec!["git".into(), "neovim".into(), "zsh".into(), "tmux".into()],
            },
        ),
    ])
}

/// =========================
/// Default Packages
/// =========================

pub fn default_packages() -> HashMap<String, Package> {
    HashMap::from([
        (
            "git".into(),
            Package {
                name: "git".into(),
                manager: "pacman".into(),
                description: "Distributed version control".into(),
            },
        ),
        (
            "neovim".into(),
            Package {
                name: "neovim".into(),
                manager: "pacman".into(),
                description: "Modern Vim editor".into(),
            },
        ),
        (
            "gcc".into(),
            Package {
                name: "gcc".into(),
                manager: "pacman".into(),
                description: "GNU Compiler Collection".into(),
            },
        ),
        (
            "clang".into(),
            Package {
                name: "clang".into(),
                manager: "pacman".into(),
                description: "LLVM C/C++ Compiler".into(),
            },
        ),
        (
            "cmake".into(),
            Package {
                name: "cmake".into(),
                manager: "pacman".into(),
                description: "Build system generator".into(),
            },
        ),
        (
            "gdb".into(),
            Package {
                name: "gdb".into(),
                manager: "pacman".into(),
                description: "GNU Debugger".into(),
            },
        ),
        (
            "rustup".into(),
            Package {
                name: "rustup".into(),
                manager: "script".into(),
                description: "Rust toolchain installer".into(),
            },
        ),
        (
            "cargo".into(),
            Package {
                name: "cargo".into(),
                manager: "rustup".into(),
                description: "Rust package manager".into(),
            },
        ),
        (
            "kitty".into(),
            Package {
                name: "kitty".into(),
                manager: "pacman".into(),
                description: "GPU accelerated terminal".into(),
            },
        ),
        (
            "hyprland".into(),
            Package {
                name: "hyprland".into(),
                manager: "pacman".into(),
                description: "Wayland compositor".into(),
            },
        ),
        (
            "waybar".into(),
            Package {
                name: "waybar".into(),
                manager: "pacman".into(),
                description: "Wayland status bar".into(),
            },
        ),
        (
            "wofi".into(),
            Package {
                name: "wofi".into(),
                manager: "pacman".into(),
                description: "Wayland launcher".into(),
            },
        ),
        (
            "thunar".into(),
            Package {
                name: "thunar".into(),
                manager: "pacman".into(),
                description: "File manager".into(),
            },
        ),
        (
            "curl".into(),
            Package {
                name: "curl".into(),
                manager: "pacman".into(),
                description: "Transfer data from URLs".into(),
            },
        ),
        (
            "wget".into(),
            Package {
                name: "wget".into(),
                manager: "pacman".into(),
                description: "Network downloader".into(),
            },
        ),
        (
            "tmux".into(),
            Package {
                name: "tmux".into(),
                manager: "pacman".into(),
                description: "Terminal multiplexer".into(),
            },
        ),
        (
            "zsh".into(),
            Package {
                name: "zsh".into(),
                manager: "pacman".into(),
                description: "Z Shell".into(),
            },
        ),
        (
            "nmap".into(),
            Package {
                name: "nmap".into(),
                manager: "pacman".into(),
                description: "Network scanner".into(),
            },
        ),
        (
            "wireshark".into(),
            Package {
                name: "wireshark".into(),
                manager: "pacman".into(),
                description: "Network protocol analyzer".into(),
            },
        ),
        (
            "burpsuite".into(),
            Package {
                name: "burpsuite".into(),
                manager: "aur".into(),
                description: "Web security testing suite".into(),
            },
        ),
        (
            "john".into(),
            Package {
                name: "john".into(),
                manager: "pacman".into(),
                description: "Password cracker".into(),
            },
        ),
        (
            "hydra".into(),
            Package {
                name: "hydra".into(),
                manager: "pacman".into(),
                description: "Login brute-force tool".into(),
            },
        ),
    ])
}

/// =========================
/// Default Options
/// =========================

pub fn default_options() -> Vec<OptionItem> {
    vec![
        OptionItem {
            name: "Install Required".into(),
            enabled: true,
        },
        OptionItem {
            name: "Install Optional".into(),
            enabled: false,
        },
        OptionItem {
            name: "Skip Installed".into(),
            enabled: true,
        },
        OptionItem {
            name: "Update Database".into(),
            enabled: true,
        },
        OptionItem {
            name: "Enable AUR".into(),
            enabled: true,
        },
        OptionItem {
            name: "Dry Run".into(),
            enabled: false,
        },
        OptionItem {
            name: "Run Hooks".into(),
            enabled: true,
        },
    ]
}
