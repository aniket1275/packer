use anyhow::Result;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use portable_pty::{CommandBuilder, MasterPty, PtySize, native_pty_system};
use ratatui::{Frame, layout::Rect};
use std::{
    io::{Read, Write},
    sync::{Arc, Mutex},
    thread,
};
use tui_term::widget::PseudoTerminal;
use vt100::Parser;

pub struct PtyTerminal {
    parser: Arc<Mutex<Parser>>,

    writer: Box<dyn Write + Send>,

    master: Box<dyn MasterPty + Send>,

    finished: bool,
}

impl PtyTerminal {
    pub fn spawn(program: &str, args: Vec<String>) -> Result<Self> {
        //--------------------------------------------------
        // Create PTY
        //--------------------------------------------------

        let pty_system = native_pty_system();

        let pair = pty_system.openpty(PtySize {
            rows: 30,
            cols: 120,
            pixel_width: 0,
            pixel_height: 0,
        })?;

        //--------------------------------------------------
        // Build command
        //--------------------------------------------------

        let mut command = CommandBuilder::new(program);

        for arg in args {
            command.arg(arg);
        }

        //--------------------------------------------------
        // Spawn process
        //--------------------------------------------------

        let _child = pair.slave.spawn_command(command)?;

        drop(pair.slave);

        //--------------------------------------------------
        // Reader / Writer
        //--------------------------------------------------

        let mut reader = pair.master.try_clone_reader()?;

        let writer = pair.master.take_writer()?;

        //--------------------------------------------------
        // VT100 parser
        //--------------------------------------------------

        let parser = Arc::new(Mutex::new(Parser::new(30, 120, 5000)));

        let parser_clone = parser.clone();

        //--------------------------------------------------
        // Background reader
        //--------------------------------------------------

        thread::spawn(move || {
            let mut buffer = [0u8; 4096];

            loop {
                match reader.read(&mut buffer) {
                    Ok(0) => break,

                    Ok(n) => {
                        if let Ok(mut parser) = parser_clone.lock() {
                            parser.process(&buffer[..n]);
                        }
                    }

                    Err(_) => break,
                }
            }
        });

        Ok(Self {
            parser,
            writer,
            master: pair.master,
            finished: false,
        })
    }
    pub fn send_key(&mut self, key: KeyEvent) -> Result<()> {
        if let Some(bytes) = key_to_bytes(key.code, key.modifiers) {
            self.writer.write_all(&bytes)?;
            self.writer.flush()?;
        }

        Ok(())
    }

    pub fn finished(&self) -> bool {
        self.finished
    }

    pub fn draw(&self, frame: &mut Frame, area: Rect) {
        let parser = self.parser.lock().unwrap();

        let widget = PseudoTerminal::new(parser.screen());

        frame.render_widget(widget, area);
    }

    pub fn resize(&mut self, rows: u16, cols: u16) -> Result<()> {
        self.master.resize(PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        })?;

        Ok(())
    }
}

fn key_to_bytes(code: KeyCode, modifiers: KeyModifiers) -> Option<Vec<u8>> {
    //--------------------------------------------------------
    // Ctrl + Letter
    //--------------------------------------------------------

    if modifiers.contains(KeyModifiers::CONTROL) {
        if let KeyCode::Char(c) = code {
            let ascii = c.to_ascii_lowercase() as u8;

            if (b'a'..=b'z').contains(&ascii) {
                return Some(vec![ascii - b'a' + 1]);
            }
        }
    }

    //--------------------------------------------------------
    // Normal Keys
    //--------------------------------------------------------

    match code {
        KeyCode::Char(c) => {
            let mut buf = [0; 4];
            Some(c.encode_utf8(&mut buf).as_bytes().to_vec())
        }

        KeyCode::Enter => Some(vec![b'\r']),

        KeyCode::Backspace => Some(vec![0x7f]),

        KeyCode::Tab => Some(vec![b'\t']),

        KeyCode::Esc => Some(vec![0x1b]),

        KeyCode::Up => Some(b"\x1b[A".to_vec()),

        KeyCode::Down => Some(b"\x1b[B".to_vec()),

        KeyCode::Right => Some(b"\x1b[C".to_vec()),

        KeyCode::Left => Some(b"\x1b[D".to_vec()),

        KeyCode::Home => Some(b"\x1b[H".to_vec()),

        KeyCode::End => Some(b"\x1b[F".to_vec()),

        KeyCode::PageUp => Some(b"\x1b[5~".to_vec()),

        KeyCode::PageDown => Some(b"\x1b[6~".to_vec()),

        KeyCode::Delete => Some(b"\x1b[3~".to_vec()),

        _ => None,
    }
}
