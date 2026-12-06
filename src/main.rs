use ratatui::crossterm::event;

fn main() -> std::io::Result<()> {
    ratatui::run(|terminal| {
        terminal.draw(|frame| frame.render_widget("Hello", frame.area()))?;
        event::read()?;
        Ok(())
    })
}
