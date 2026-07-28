use std::collections::{HashMap, HashSet};

use color_eyre::Result;
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::widgets::ListState;

use crate::{
    data::{Group, OptionItem, Package, default_groups, default_options, default_packages},
    pty::PtyTerminal,
};

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub enum Focus {
    #[default]
    Groups,
    Options,
    Packages,
    Details,
    Logs,
}

pub struct AppState {
    //=========================================================
    // UI
    //=========================================================
    pub focus: Focus,

    pub group_state: ListState,
    pub option_state: ListState,
    pub package_state: ListState,

    //=========================================================
    // Databases
    //=========================================================
    pub groups_db: HashMap<String, Group>,
    pub packages_db: HashMap<String, Package>,
    pub options_db: Vec<OptionItem>,

    //=========================================================
    // User Selection
    //=========================================================
    pub selected_groups: HashSet<String>,
    pub selected_packages: HashSet<String>,

    //=========================================================
    // Embedded Terminal
    //=========================================================
    pub terminal: Option<PtyTerminal>,
    pub terminal_active: bool,
}

impl Default for AppState {
    fn default() -> Self {
        let mut group_state = ListState::default();
        group_state.select(Some(0));

        let mut option_state = ListState::default();
        option_state.select(Some(0));

        let mut package_state = ListState::default();
        package_state.select(Some(0));

        Self {
            focus: Focus::default(),

            group_state,
            option_state,
            package_state,

            groups_db: default_groups(),
            packages_db: default_packages(),
            options_db: default_options(),

            selected_groups: HashSet::new(),
            selected_packages: HashSet::new(),

            terminal: None,
            terminal_active: false,
        }
    }
}

impl AppState {
    //--------------------------------------------------------
    // Focus
    //--------------------------------------------------------

    pub fn is_focused(&self, focus: Focus) -> bool {
        self.focus == focus
    }

    //--------------------------------------------------------
    // Terminal
    //--------------------------------------------------------

    pub fn terminal_active(&self) -> bool {
        self.terminal_active
    }

    pub fn close_terminal(&mut self) {
        self.terminal_active = false;
    }

    pub fn handle_terminal_key(&mut self, key: KeyEvent) -> Result<bool> {
        let Some(term) = self.terminal.as_mut() else {
            return Ok(false);
        };

        if key.code == KeyCode::Esc {
            self.terminal_active = false;
            return Ok(true);
        }

        term.send_key(key)
            .map_err(|e| color_eyre::Report::msg(e.to_string()))?;

        Ok(true)
    }

    //--------------------------------------------------------
    // Install
    //--------------------------------------------------------

    pub fn start_install(&mut self) -> Result<()> {
        if self.terminal.is_some() {
            return Ok(());
        }
        self.terminal_active = true;

        let mut args = vec!["pacman".to_string(), "-S".to_string(), "git".to_string()];

        let mut packages = self.selected_package_names();

        if packages.is_empty() {
            return Ok(());
        }

        args.append(&mut packages);

        let terminal = PtyTerminal::spawn("sudo", args).map_err(|e| color_eyre::eyre::eyre!(e))?;

        self.terminal = Some(terminal);
        Ok(())
    }

    //--------------------------------------------------------
    // Sorted data
    //--------------------------------------------------------

    pub fn groups(&self) -> Vec<&Group> {
        let mut groups: Vec<_> = self.groups_db.values().collect();
        groups.sort_by(|a, b| a.name.cmp(&b.name));
        groups
    }

    pub fn selected_package_names(&self) -> Vec<String> {
        let mut packages: Vec<_> = self.selected_packages.iter().cloned().collect();

        packages.sort();

        packages
    }

    //--------------------------------------------------------
    // Queue
    //--------------------------------------------------------

    pub fn rebuild_queue(&mut self) {
        self.selected_packages.clear();

        for group_name in &self.selected_groups {
            if let Some(group) = self.groups_db.get(group_name) {
                for package in &group.packages {
                    self.selected_packages.insert(package.clone());
                }
            }
        }
    }

    //--------------------------------------------------------
    // Toggle Group
    //--------------------------------------------------------

    pub fn toggle_group(&mut self) {
        let Some(index) = self.group_state.selected() else {
            return;
        };

        let group_name = {
            let groups = self.groups();

            match groups.get(index) {
                Some(group) => group.name.clone(),
                None => return,
            }
        };

        if self.selected_groups.contains(&group_name) {
            self.selected_groups.remove(&group_name);
        } else {
            self.selected_groups.insert(group_name);
        }

        self.rebuild_queue();
    }

    //--------------------------------------------------------
    // Toggle Option
    //--------------------------------------------------------

    pub fn toggle_option(&mut self) {
        let Some(index) = self.option_state.selected() else {
            return;
        };

        if let Some(option) = self.options_db.get_mut(index) {
            option.enabled = !option.enabled;
        }
    }

    //--------------------------------------------------------
    // Next
    //--------------------------------------------------------

    pub fn next(&mut self) {
        match self.focus {
            Focus::Groups => {
                let len = self.groups_db.len();

                if len == 0 {
                    return;
                }

                let i = self.group_state.selected().unwrap_or(0);

                self.group_state.select(Some((i + 1) % len));
            }

            Focus::Options => {
                let len = self.options_db.len();

                if len == 0 {
                    return;
                }

                let i = self.option_state.selected().unwrap_or(0);

                self.option_state.select(Some((i + 1) % len));
            }

            Focus::Packages => {
                let len = self.selected_packages.len();

                if len == 0 {
                    return;
                }

                let i = self.package_state.selected().unwrap_or(0);

                self.package_state.select(Some((i + 1) % len));
            }

            _ => {}
        }
    }

    //--------------------------------------------------------
    // Previous
    //--------------------------------------------------------

    pub fn previous(&mut self) {
        match self.focus {
            Focus::Groups => {
                let len = self.groups_db.len();

                if len == 0 {
                    return;
                }

                let i = self.group_state.selected().unwrap_or(0);

                self.group_state.select(Some((i + len - 1) % len));
            }

            Focus::Options => {
                let len = self.options_db.len();

                if len == 0 {
                    return;
                }

                let i = self.option_state.selected().unwrap_or(0);

                self.option_state.select(Some((i + len - 1) % len));
            }

            Focus::Packages => {
                let len = self.selected_packages.len();

                if len == 0 {
                    return;
                }

                let i = self.package_state.selected().unwrap_or(0);

                self.package_state.select(Some((i + len - 1) % len));
            }

            _ => {}
        }
    }
}
