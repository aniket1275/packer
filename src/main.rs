mod app;
mod data;
mod pty;
mod ui;
use app::{AppState, Focus};
use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode, KeyModifiers};
use ratatui::DefaultTerminal;
use std::time::Duration;

fn main() -> Result<()> {
    color_eyre::install()?;

    ratatui::run(run)?;

    Ok(())
}

fn run(terminal: &mut DefaultTerminal) -> Result<()> {
    let mut app = AppState::default();

    loop {
        terminal.draw(|frame| {
            ui::draw(frame, &mut app);
        })?;
        if event::poll(Duration::from_millis(16))? {
            if let Event::Key(key) = event::read()? {
                //----------------------------------------------------
                // Global Quit (Ctrl + Q)
                //----------------------------------------------------
                if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('q') {
                    break;
                }

                //----------------------------------------------------
                // PTY Active
                //----------------------------------------------------
                if app.terminal_active() {
                    if key.code == KeyCode::Esc {
                        app.close_terminal();

                        // Optional: move focus back to packages
                        app.focus = Focus::Packages;

                        continue;
                    }

                    app.handle_terminal_key(key)?;
                    continue;
                }

                //----------------------------------------------------
                // Normal UI
                //----------------------------------------------------
                match key.code {
                    //----------------------------------
                    // Quit
                    //----------------------------------
                    KeyCode::Char('q') => {
                        app.close_terminal();
                        break;
                    }

                    //----------------------------------
                    // Focus
                    //----------------------------------
                    KeyCode::Char('G') => app.focus = Focus::Groups,
                    KeyCode::Char('O') => app.focus = Focus::Options,
                    KeyCode::Char('P') => app.focus = Focus::Packages,
                    KeyCode::Char('D') => app.focus = Focus::Details,
                    KeyCode::Char('L') => app.focus = Focus::Logs,

                    //----------------------------------
                    // Navigation
                    //----------------------------------
                    KeyCode::Up | KeyCode::Char('k') => {
                        app.previous();
                    }

                    KeyCode::Down | KeyCode::Char('j') => {
                        app.next();
                    }

                    //----------------------------------
                    // Toggle
                    //----------------------------------
                    KeyCode::Char(' ') => match app.focus {
                        Focus::Groups => app.toggle_group(),
                        Focus::Options => app.toggle_option(),
                        _ => {}
                    },

                    //----------------------------------
                    // Run Command
                    //----------------------------------
                    KeyCode::Char('i') => {
                        app.start_install()?;
                    }

                    _ => {}
                }
            }
        }
    }

    Ok(())
}
