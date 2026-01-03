use ratatui::{
    buffer::Buffer, layout::{Alignment, Constraint, Layout, Rect}, style::{Color, Style, Stylize}, text::{Line, Span}, widgets::{Block, BorderType, List, ListItem, Paragraph, Widget}
};

use crate::app::App;

impl Widget for &App {
    /// Renders the user interface widgets.
    ///
    // This is where you add new widgets.
    // See the following resources:
    // - https://docs.rs/ratatui/latest/ratatui/widgets/index.html
    // - https://github.com/ratatui/ratatui/tree/master/examples
    fn render(self, area: Rect, buf: &mut Buffer) {
        let layout = Layout::vertical([Constraint::Min(5), Constraint::Length(4)]);
        let rects = area.layout_vec(&layout);
        let mut list_items = Vec::<ListItem>::new();

        for i in &self.list {
            list_items.push(ListItem::new(Line::from(Span::styled(
                format!("item: {}",i),
                Style::default().fg(Color::Yellow),
            ))));
        }
    
        let list = List::new(list_items).block(Block::bordered());
    let block = Block::bordered();
        list.render(rects[0], buf);
        block.render(rects[1], buf);
    }
}
