use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    prelude::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, BorderType, Borders, List, ListItem, Paragraph},
};

use crate::app::{AppState, Focus};

/// ------------------------------------------------------------
/// Colors
/// ------------------------------------------------------------

const BLUE: Color = Color::Rgb(137, 180, 250);
const ORANGE: Color = Color::Rgb(250, 179, 135);

/// ------------------------------------------------------------
/// Draw Whole UI
/// ------------------------------------------------------------

pub fn draw(frame: &mut Frame, app: &mut AppState) {
    let layout = Layout::default()
        .direction(Direction::Horizontal)
        .margin(1)
        .spacing(1)
        .constraints([Constraint::Percentage(30), Constraint::Percentage(70)])
        .split(frame.area());

    let left = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // L0
            Constraint::Fill(1),   // L1
            Constraint::Fill(1),   // L2
            Constraint::Fill(1),   // L3
        ])
        .split(layout[0]);

    let right = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(80), Constraint::Percentage(20)])
        .split(layout[1]);

    draw_os(frame, left[0]);

    draw_groups(frame, left[1], app);
    draw_options(frame, left[2], app);
    draw_packages(frame, left[3], app);
    draw_details(frame, right[0], app);

    draw_logs(frame, right[1], app);
}

/// ------------------------------------------------------------
/// Shared Border Style
/// ------------------------------------------------------------

fn border_style(app: &AppState, focus: Focus) -> Style {
    if app.is_focused(focus) {
        Style::default().fg(ORANGE)
    } else {
        Style::default().fg(BLUE)
    }
}

/// ------------------------------------------------------------
/// L0
/// ------------------------------------------------------------

fn draw_os(frame: &mut Frame, area: Rect) {
    let os = std::env::consts::OS;

    frame.render_widget(
        Paragraph::new(os).block(
            Block::default()
                .title(Line::from("[O]S"))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(BLUE)),
        ),
        area,
    );
}

/// ------------------------------------------------------------
/// L1
/// ------------------------------------------------------------

fn draw_groups(frame: &mut Frame, area: Rect, app: &mut AppState) {
    let items: Vec<ListItem> = app
        .groups()
        .iter()
        .map(|group| {
            let checked = if app.selected_groups.contains(&group.name) {
                "󰄲"
            } else {
                "󰄱"
            };

            ListItem::new(format!("{checked} {}", group.name))
        })
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .title(Line::from("[G]roups"))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(border_style(app, Focus::Groups)),
        )
        .highlight_symbol("❯ ")
        .highlight_style(Style::default().fg(ORANGE).add_modifier(Modifier::BOLD));

    frame.render_stateful_widget(list, area, &mut app.group_state);
}

fn draw_options(frame: &mut Frame, area: Rect, app: &mut AppState) {
    let items: Vec<ListItem> = app
        .options_db
        .iter()
        .map(|option| {
            let checked = if option.enabled { "󰄲" } else { "󰄱" };

            ListItem::new(format!("{checked} {}", option.name))
        })
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .title(Line::from("[O]ptions"))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(border_style(app, Focus::Options)),
        )
        .highlight_symbol("❯ ")
        .highlight_style(Style::default().fg(ORANGE).add_modifier(Modifier::BOLD));

    frame.render_stateful_widget(list, area, &mut app.option_state);
}

fn draw_packages(frame: &mut Frame, area: Rect, app: &mut AppState) {
    let items: Vec<ListItem> = app
        .selected_package_names()
        .iter()
        .map(|pkg| ListItem::new(pkg.clone()))
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .title(Line::from("[P]ackages"))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(border_style(app, Focus::Packages)),
        )
        .highlight_symbol("❯ ")
        .highlight_style(Style::default().fg(ORANGE).add_modifier(Modifier::BOLD));

    frame.render_stateful_widget(list, area, &mut app.package_state);
}

fn draw_details(frame: &mut Frame, area: Rect, app: &mut AppState) {
    //--------------------------------------------------------
    // If PTY is running, render interactive terminal
    //--------------------------------------------------------
    let style = border_style(app, Focus::Details);

    if let Some(term) = app.terminal.as_mut() {
        frame.render_widget(
            Block::default()
                .title("[D]etails")
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(style),
            area,
        );

        let inner = area.inner(ratatui::layout::Margin {
            horizontal: 1,
            vertical: 1,
        });

        term.resize(inner.height, inner.width).ok();
        term.draw(frame, inner);

        return;
    }

    if app.terminal.is_some() {
        println!("PTY ACTIVE");
    }

    //--------------------------------------------------------
    // Otherwise show package information
    //--------------------------------------------------------

    let mut packages: Vec<_> = app.selected_packages.iter().collect();
    packages.sort();

    let text = if let Some(index) = app.package_state.selected() {
        if let Some(package_name) = packages.get(index) {
            if let Some(package) = app.packages_db.get(*package_name) {
                format!(
                    "Name        : {}\n\
Manager     : {}\n\
Description : {}\n",
                    package.name, package.manager, package.description,
                )
            } else {
                "Package not found".to_string()
            }
        } else {
            "No package selected".to_string()
        }
    } else {
        "No package selected".to_string()
    };

    frame.render_widget(
        Paragraph::new(text).block(
            Block::default()
                .title("[D]etails")
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(border_style(app, Focus::Details)),
        ),
        area,
    );
}
fn draw_logs(frame: &mut Frame, area: Rect, app: &AppState) {
    let logs = vec![
        "Ready",
        "Waiting for input",
        "Press <Space> to toggle",
        "Press I to install",
    ];

    frame.render_widget(
        Paragraph::new(logs.join("\n")).block(
            Block::default()
                .title("[L]ogs")
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(border_style(app, Focus::Logs)),
        ),
        area,
    );
}
