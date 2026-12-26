use accesskit::{Node, NodeId, Role, TextPosition, TextSelection, TreeId, TreeInfo, TreeUpdate};
use std::convert::TryFrom;
use unicode_segmentation::UnicodeSegmentation;
use wezterm_term::Line;

const WINDOW_ID: NodeId = NodeId(0);
const TERMINAL_ID: NodeId = NodeId(1);
const FIRST_LINE_ID: u64 = 2;

#[derive(Default)]
pub struct AccessibilityState {
    /// Something (a screen reader) has asked for an accessibility tree.
    pub active: bool,
    /// A tree update is pending, waiting for its timer.
    pub update_pending: bool,
}

/// `cursor` is (row on screen, column in cells)
pub fn screen_tree(lines: &[Line], cursor: Option<(usize, usize)>) -> TreeUpdate {
    let mut nodes = Vec::new();
    let mut line_ids = Vec::new();
    for (row, line) in lines.iter().enumerate() {
        let id = NodeId(FIRST_LINE_ID + row as u64);
        line_ids.push(id);
        let run = text_run_for_line(&line.as_str(), line.last_cell_was_wrapped());
        nodes.push((id, run));
    }

    let mut terminal = Node::new(Role::Terminal);
    terminal.set_label("Terminal");
    if let Some((row, column)) = cursor {
        if let Some(line) = lines.get(row) {
            let position = TextPosition {
                node: NodeId(FIRST_LINE_ID + row as u64),
                character_index: character_index(line, column),
            };
            terminal.set_text_selection(TextSelection {
                anchor: position,
                focus: position,
            })
        }
    }
    terminal.set_children(line_ids);
    nodes.push((TERMINAL_ID, terminal));

    let mut window = Node::new(Role::Window);
    window.set_label("WezTerm");
    window.set_children(vec![TERMINAL_ID]);
    nodes.push((WINDOW_ID, window));

    TreeUpdate {
        nodes,
        tree: Some(TreeInfo::new(WINDOW_ID)),
        tree_id: TreeId::ROOT,
        focus: TERMINAL_ID,
    }
}

/// Return the position in the lines' character_lengths array of the character under the cursor. Starts from 0.
fn character_index(line: &Line, column: usize) -> usize {
    // Cell_index is the running sum of the cell widths (columns). Therefore, counting the cells
    // which start before column gives us the index of the character under the cursor. We add cell.width()
    // to accout for the cursor at a column "inside" a wide character
    line.visible_cells()
        .filter(|cell| cell.cell_index() + cell.width() <= column)
        .count()
}

fn text_run_for_line(text: &str, wrapped: bool) -> Node {
    let mut value = text.to_string();
    if !wrapped {
        value.push('\n');
    }
    // AccessKit's character is one selectable unit; we use graphemes
    let mut character_lengths: Vec<u8> = Vec::new();
    // word_starts holds the character positions -- this will correspond to the index below
    let mut word_starts: Vec<u8> = Vec::new();

    let mut prev_space = true;
    for (idx, grapheme) in value.graphemes(true).enumerate() {
        character_lengths.push(grapheme.len() as u8);
        if grapheme.chars().all(char::is_whitespace) {
            prev_space = true;
        } else if prev_space {
            // A row longer than 255 characters will not get proper navigation.
            if let Ok(idx) = u8::try_from(idx) {
                word_starts.push(idx);
                prev_space = false;
            }
        }
    }

    let mut node = Node::new(Role::TextRun);
    node.set_value(value);
    node.set_character_lengths(character_lengths);
    node.set_word_starts(word_starts);
    node
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths_are_bytes_per_character() {
        let node = text_run_for_line("é 🎉", false);
        assert_eq!(node.character_lengths(), [2, 1, 4, 1]);
    }

    #[test]
    fn finds_word_starts() {
        let node = text_run_for_line("echo hi", false);
        assert_eq!(node.word_starts(), [0, 5]);
    }

    #[test]
    fn wrapped_line_has_no_newline() {
        let node = text_run_for_line("abc", true);
        assert_eq!(node.value(), Some("abc"));
    }

    #[test]
    fn every_child_is_in_the_tree() {
        let update = screen_tree(&[], None);
        let ids: Vec<NodeId> = update.nodes.iter().map(|(id, _)| *id).collect();
        for (_, node) in &update.nodes {
            assert!(node.children().iter().all(|child| ids.contains(child)));
        }
    }

    #[test]
    fn wide_characters_take_two_columns() {
        let line = Line::from_text("中a", &Default::default(), 0, None);
        assert_eq!(character_index(&line, 0), 0);
        assert_eq!(character_index(&line, 2), 1);
        assert_eq!(character_index(&line, 50), 2);
        assert_eq!(character_index(&line, 1), 0);
    }
}
