use color_eyre::eyre::Result;
use ratatui::{
    crossterm::event::{self, Event},
    widgets::{Paragraph, Widget},
    DefaultTerminal, Frame
};

#[derive(Debug, Default)]
struct AppState{
    // Holds list of ToDo items
    items:Vec<TodoItem>,
}

#[derive(Debug, Default)]
struct TodoItem {
    is_done:bool,
    description: String,

}

fn main() -> Result<()> {
    // println!("Hello, world!");
    // let mut state = AppState::default();

    let _ = color_eyre::install();

    //  initiate new term
    let terminal = ratatui ::init();
    let result = run(terminal);

    // restore the term
    ratatui::restore();
    result
}

fn run(mut terminal: DefaultTerminal) -> Result<()>{
    loop{
        // Rendering
terminal.draw(render)?;
        // Input handling
        if let Event::Key(key) = event::read()? {
            match key.code {
                event::KeyCode::Esc => {
                    break;
                }
                _ => {}
            }
        }
    }
    // prevent error warnings
    Ok(())
}

fn render(frame:&mut Frame){
    // let border_area = Layout::vertical([Constraint::Fill(1)])

    Paragraph::new("Hello from application").render(frame.area(), frame.buffer_mut());
}