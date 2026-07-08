use color_eyre::Result;
use color_eyre::eyre::Ok;
use crossterm::event::{self, Event, KeyCode};
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Direction, Layout},
    prelude::{Color, Style},
    text::Line,
    widgets::{Block, BorderType, Borders, Paragraph},
};

#[derive(Debug, Default, PartialEq, Eq)]
enum Focus {
    #[default]
    Groups,
    Options,
    Packages,
    Details,
    Logs,
}

#[derive(Debug, Default)]
struct AppState {
    focus: Focus,
}
impl AppState {
    fn is_focused(&self, focus: Focus) -> bool {
        self.focus == focus
    }
}

fn main() -> Result<()> {
    color_eyre::install()?;
    ratatui::run(app)?;
    Ok(())
}

fn app(terminal: &mut DefaultTerminal) -> Result<()> {
    let mut app = AppState::default();

    loop {
        terminal.draw(|frame| render(frame, &app))?;

        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Char('q') => break,

                KeyCode::Char('G') => app.focus = Focus::Groups,
                KeyCode::Char('O') => app.focus = Focus::Options,
                KeyCode::Char('P') => app.focus = Focus::Packages,
                KeyCode::Char('D') => app.focus = Focus::Details,
                KeyCode::Char('L') => app.focus = Focus::Logs,

                _ => {}
            }
        }
    }

    Ok(())
}

fn render(frame: &mut Frame, app: &AppState) {
    let layout = Layout::default()
        .direction(Direction::Horizontal)
        .spacing(2)
        .margin(1)
        .constraints(vec![Constraint::Percentage(30), Constraint::Percentage(70)])
        .split(frame.area());
    let left_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(vec![
            Constraint::Percentage(10),
            Constraint::Percentage(30),
            Constraint::Percentage(30),
            Constraint::Percentage(30),
        ])
        .split(layout[0]);
    let right_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(vec![Constraint::Percentage(80), Constraint::Percentage(20)])
        .split(layout[1]);

    frame.render_widget(
        Paragraph::new("left1").block(
            Block::new()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title_top(Line::from("[O]s").left_aligned())
                .border_style(Style::new().fg(Color::Rgb(137, 180, 250))),
        ),
        left_layout[0],
    );

    frame.render_widget(
        Paragraph::new("left2").block(
            Block::new()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title_top(Line::from("[G]roups").left_aligned())
                .border_style(Style::new().fg(if app.is_focused(Focus::Groups) {
                    Color::Rgb(250, 179, 135)
                } else {
                    Color::Rgb(137, 180, 250)
                })),
        ),
        left_layout[1],
    );

    frame.render_widget(
        Paragraph::new("left3").block(
            Block::new()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title_top(Line::from("[O]ptions").left_aligned())
                .border_style(Style::new().fg(if app.is_focused(Focus::Options) {
                    Color::Rgb(250, 179, 135)
                } else {
                    Color::Rgb(137, 180, 250)
                })),
        ),
        left_layout[2],
    );
    frame.render_widget(
        Paragraph::new("left4").block(
            Block::new()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title_top(Line::from("[P]ackages").left_aligned())
                .border_style(Style::new().fg(if app.is_focused(Focus::Packages) {
                    Color::Rgb(250, 179, 135)
                } else {
                    Color::Rgb(137, 180, 250)
                })),
        ),
        left_layout[3],
    );
    frame.render_widget(
        Paragraph::new("right1").block(
            Block::new()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title_top(Line::from("[D]etails").left_aligned())
                .border_style(Style::new().fg(if app.is_focused(Focus::Details) {
                    Color::Rgb(250, 179, 135)
                } else {
                    Color::Rgb(137, 180, 250)
                })),
        ),
        right_layout[0],
    );
    frame.render_widget(
        Paragraph::new("right2").block(
            Block::new()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title_top(Line::from("[L]ogs").left_aligned())
                .border_style(Style::new().fg(if app.is_focused(Focus::Logs) {
                    Color::Rgb(250, 179, 135)
                } else {
                    Color::Rgb(137, 180, 250)
                })),
        ),
        right_layout[1],
    );
}
