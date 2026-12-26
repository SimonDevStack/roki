use color_eyre::eyre::Result;
use ratatui::{DefaultTerminal, Frame};
use std::io;

enum CurrentScreen {
    Main,
    Settings,
}

pub fn run_ui() -> color_eyre::Result<()> {
    color_eyre::install()?;
    //ratatui::run(app)?;
    Ok(())
}

struct App {
    exit: bool,
    reply: String,
    input: String,
    screen: CurrentScreen,
}

impl App {
    pub fn run(&mut self, terminal: &DefaultTerminal) -> io::Result<()> {}

    fn draw(&self) {
        match self.screen {
            Main => self.draw_main(),
            Settings => self.draw_settings(),
        }
    }

    fn draw_settings(&mut self) {
        todo!();
    }

    fn draw_main(&mut self) {
        todo!();
    }
}
