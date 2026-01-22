//! Move session to group dialog

use crossterm::event::{KeyCode, KeyEvent};
use ratatui::prelude::*;
use ratatui::widgets::*;
use tui_input::backend::crossterm::EventHandler;
use tui_input::Input;

use super::DialogResult;
use crate::tui::components::render_text_field;
use crate::tui::styles::Theme;

pub struct MoveToGroupData {
    pub new_group: String,
}

pub struct MoveToGroupDialog {
    session_title: String,
    current_group: String,
    new_group: Input,
    existing_groups: Vec<String>,
    selected_index: usize,
    mode: InputMode,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum InputMode {
    List,
    TextInput,
}

impl MoveToGroupDialog {
    pub fn new(session_title: &str, current_group: &str, existing_groups: Vec<String>) -> Self {
        let mut sorted_groups: Vec<String> = existing_groups
            .into_iter()
            .filter(|g| !g.is_empty())
            .collect();
        sorted_groups.sort();
        sorted_groups.dedup();

        let mut groups = vec!["(No Group)".to_string()];
        groups.extend(sorted_groups);

        let selected_index = if current_group.is_empty() {
            0
        } else {
            groups.iter().position(|g| g == current_group).unwrap_or(0)
        };

        Self {
            session_title: session_title.to_string(),
            current_group: current_group.to_string(),
            new_group: Input::default(),
            existing_groups: groups,
            selected_index,
            mode: InputMode::List,
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> DialogResult<MoveToGroupData> {
        match self.mode {
            InputMode::List => self.handle_list_key(key),
            InputMode::TextInput => self.handle_text_input_key(key),
        }
    }

    fn handle_list_key(&mut self, key: KeyEvent) -> DialogResult<MoveToGroupData> {
        match key.code {
            KeyCode::Esc => DialogResult::Cancel,
            KeyCode::Enter => {
                let new_group = if self.selected_index == 0 {
                    String::new()
                } else if self.selected_index == self.existing_groups.len() {
                    self.mode = InputMode::TextInput;
                    return DialogResult::Continue;
                } else {
                    self.existing_groups[self.selected_index].clone()
                };
                DialogResult::Submit(MoveToGroupData { new_group })
            }
            KeyCode::Up | KeyCode::Char('k') => {
                if self.selected_index > 0 {
                    self.selected_index -= 1;
                }
                DialogResult::Continue
            }
            KeyCode::Down | KeyCode::Char('j') => {
                let max_index = self.existing_groups.len();
                if self.selected_index < max_index {
                    self.selected_index += 1;
                }
                DialogResult::Continue
            }
            KeyCode::Char('n') => {
                self.selected_index = self.existing_groups.len();
                self.mode = InputMode::TextInput;
                DialogResult::Continue
            }
            _ => DialogResult::Continue,
        }
    }

    fn handle_text_input_key(&mut self, key: KeyEvent) -> DialogResult<MoveToGroupData> {
        match key.code {
            KeyCode::Esc => {
                self.mode = InputMode::List;
                self.new_group = Input::default();
                DialogResult::Continue
            }
            KeyCode::Enter => {
                let value = self.new_group.value().trim().to_string();
                if value.is_empty() {
                    self.mode = InputMode::List;
                    DialogResult::Continue
                } else {
                    DialogResult::Submit(MoveToGroupData { new_group: value })
                }
            }
            _ => {
                self.new_group
                    .handle_event(&crossterm::event::Event::Key(key));
                DialogResult::Continue
            }
        }
    }

    pub fn render(&self, frame: &mut Frame, area: Rect, theme: &Theme) {
        let dialog_width = 50;
        let list_height = (self.existing_groups.len() + 2).min(8) as u16;
        let dialog_height = 8 + list_height;
        let x = area.x + (area.width.saturating_sub(dialog_width)) / 2;
        let y = area.y + (area.height.saturating_sub(dialog_height)) / 2;

        let dialog_area = Rect {
            x,
            y,
            width: dialog_width.min(area.width),
            height: dialog_height.min(area.height),
        };

        frame.render_widget(Clear, dialog_area);

        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.accent))
            .title(" Move to Group ")
            .title_style(Style::default().fg(theme.title).bold());

        let inner = block.inner(dialog_area);
        frame.render_widget(block, dialog_area);

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(1)
            .constraints([
                Constraint::Length(2),
                Constraint::Length(2),
                Constraint::Min(3),
                Constraint::Length(2),
            ])
            .split(inner);

        let session_line = Line::from(vec![
            Span::styled("Session: ", Style::default().fg(theme.dimmed)),
            Span::styled(&self.session_title, Style::default().fg(theme.text)),
        ]);
        frame.render_widget(Paragraph::new(session_line), chunks[0]);

        let current_group_display = if self.current_group.is_empty() {
            "(No Group)"
        } else {
            &self.current_group
        };
        let current_line = Line::from(vec![
            Span::styled("Current: ", Style::default().fg(theme.dimmed)),
            Span::styled(current_group_display, Style::default().fg(theme.text)),
        ]);
        frame.render_widget(Paragraph::new(current_line), chunks[1]);

        match self.mode {
            InputMode::List => {
                self.render_list(frame, chunks[2], theme);
            }
            InputMode::TextInput => {
                render_text_field(
                    frame,
                    chunks[2],
                    "New group:",
                    &self.new_group,
                    true,
                    None,
                    theme,
                );
            }
        }

        let hint = match self.mode {
            InputMode::List => Line::from(vec![
                Span::styled("j/k", Style::default().fg(theme.hint)),
                Span::raw(" navigate  "),
                Span::styled("Enter", Style::default().fg(theme.hint)),
                Span::raw(" select  "),
                Span::styled("n", Style::default().fg(theme.hint)),
                Span::raw(" new  "),
                Span::styled("Esc", Style::default().fg(theme.hint)),
                Span::raw(" cancel"),
            ]),
            InputMode::TextInput => Line::from(vec![
                Span::styled("Enter", Style::default().fg(theme.hint)),
                Span::raw(" confirm  "),
                Span::styled("Esc", Style::default().fg(theme.hint)),
                Span::raw(" back"),
            ]),
        };
        frame.render_widget(Paragraph::new(hint), chunks[3]);
    }

    fn render_list(&self, frame: &mut Frame, area: Rect, theme: &Theme) {
        let mut items: Vec<ListItem> = self
            .existing_groups
            .iter()
            .enumerate()
            .map(|(i, group)| {
                let style = if i == self.selected_index {
                    Style::default().fg(theme.text).bg(theme.selection)
                } else {
                    Style::default().fg(theme.text)
                };
                ListItem::new(Line::from(Span::styled(group.as_str(), style)))
            })
            .collect();

        let new_group_style = if self.selected_index == self.existing_groups.len() {
            Style::default().fg(theme.accent).bg(theme.selection)
        } else {
            Style::default().fg(theme.accent)
        };
        items.push(ListItem::new(Line::from(Span::styled(
            "+ New Group...",
            new_group_style,
        ))));

        let list = List::new(items);
        frame.render_widget(list, area);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::empty())
    }

    #[test]
    fn test_new_dialog() {
        let dialog = MoveToGroupDialog::new(
            "Test Session",
            "work",
            vec!["work".to_string(), "personal".to_string()],
        );
        assert_eq!(dialog.session_title, "Test Session");
        assert_eq!(dialog.current_group, "work");
        assert_eq!(dialog.existing_groups.len(), 3);
        assert_eq!(dialog.existing_groups[0], "(No Group)");
        assert_eq!(dialog.existing_groups[1], "personal");
        assert_eq!(dialog.existing_groups[2], "work");
        assert_eq!(dialog.selected_index, 2);
    }

    #[test]
    fn test_esc_cancels() {
        let mut dialog = MoveToGroupDialog::new("Test", "", vec![]);
        let result = dialog.handle_key(key(KeyCode::Esc));
        assert!(matches!(result, DialogResult::Cancel));
    }

    #[test]
    fn test_select_no_group() {
        let mut dialog = MoveToGroupDialog::new("Test", "work", vec!["work".to_string()]);
        dialog.selected_index = 0;
        let result = dialog.handle_key(key(KeyCode::Enter));
        match result {
            DialogResult::Submit(data) => assert_eq!(data.new_group, ""),
            _ => panic!("Expected Submit result"),
        }
    }

    #[test]
    fn test_navigate_down() {
        let mut dialog =
            MoveToGroupDialog::new("Test", "", vec!["group1".to_string(), "group2".to_string()]);
        assert_eq!(dialog.selected_index, 0);
        dialog.handle_key(key(KeyCode::Down));
        assert_eq!(dialog.selected_index, 1);
        dialog.handle_key(key(KeyCode::Down));
        assert_eq!(dialog.selected_index, 2);
    }

    #[test]
    fn test_navigate_up() {
        let mut dialog = MoveToGroupDialog::new("Test", "", vec!["group1".to_string()]);
        dialog.selected_index = 2;
        dialog.handle_key(key(KeyCode::Up));
        assert_eq!(dialog.selected_index, 1);
        dialog.handle_key(key(KeyCode::Up));
        assert_eq!(dialog.selected_index, 0);
        dialog.handle_key(key(KeyCode::Up));
        assert_eq!(dialog.selected_index, 0);
    }

    #[test]
    fn test_select_existing_group() {
        let mut dialog = MoveToGroupDialog::new("Test", "", vec!["target".to_string()]);
        dialog.handle_key(key(KeyCode::Down));
        let result = dialog.handle_key(key(KeyCode::Enter));
        match result {
            DialogResult::Submit(data) => assert_eq!(data.new_group, "target"),
            _ => panic!("Expected Submit result"),
        }
    }

    #[test]
    fn test_new_group_mode() {
        let mut dialog = MoveToGroupDialog::new("Test", "", vec![]);
        dialog.handle_key(key(KeyCode::Char('n')));
        assert_eq!(dialog.mode, InputMode::TextInput);
    }

    #[test]
    fn test_text_input_submit() {
        let mut dialog = MoveToGroupDialog::new("Test", "", vec![]);
        dialog.mode = InputMode::TextInput;
        dialog.handle_key(key(KeyCode::Char('n')));
        dialog.handle_key(key(KeyCode::Char('e')));
        dialog.handle_key(key(KeyCode::Char('w')));
        let result = dialog.handle_key(key(KeyCode::Enter));
        match result {
            DialogResult::Submit(data) => assert_eq!(data.new_group, "new"),
            _ => panic!("Expected Submit result"),
        }
    }

    #[test]
    fn test_text_input_cancel_returns_to_list() {
        let mut dialog = MoveToGroupDialog::new("Test", "", vec![]);
        dialog.mode = InputMode::TextInput;
        dialog.handle_key(key(KeyCode::Esc));
        assert_eq!(dialog.mode, InputMode::List);
    }
}
