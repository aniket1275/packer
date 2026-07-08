mod app;
mod data;
mod ui;

use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode};
use ratatui::DefaultTerminal;

use app::{AppState, Focus};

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

        if let Event::Key(key) = event::read()? {
            match key.code {
                //----------------------------------
                // Quit
                //----------------------------------
                KeyCode::Char('q') => break,

                //----------------------------------
                // Change Focus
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
                // Install
                //----------------------------------
                KeyCode::Char('i') => {
                    println!("Installing {} packages...", app.selected_packages.len());
                }

                _ => {}
            }
        }
    }

    Ok(())
}
