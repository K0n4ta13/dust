use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Direction, Layout, Rect},
    widgets::{Block, Borders, Paragraph, Widget},
};

pub struct Ui;

impl Widget for Ui {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
            .split(area);

        let top_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(33),
                Constraint::Percentage(34),
                Constraint::Percentage(33),
            ])
            .split(chunks[0]);

        let bottom_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(chunks[1]);

        Paragraph::new("Arriba 1")
            .block(Block::default().title("Editor").borders(Borders::ALL))
            .render(top_chunks[0], buf);

        Paragraph::new("Arriba 2")
            .block(Block::default().title("Tokens").borders(Borders::ALL))
            .render(top_chunks[1], buf);

        Paragraph::new("Arriba 3")
            .block(Block::default().title("ASM").borders(Borders::ALL))
            .render(top_chunks[2], buf);

        Paragraph::new("Abajo 1")
            .block(Block::default().title("Errors").borders(Borders::ALL))
            .render(bottom_chunks[0], buf);

        Paragraph::new("Abajo 2")
            .block(
                Block::default()
                    .title("Symbols Table")
                    .borders(Borders::ALL),
            )
            .render(bottom_chunks[1], buf);
    }
}
