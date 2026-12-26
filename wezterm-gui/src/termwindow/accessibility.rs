use accesskit::{Node, NodeId, Role, TreeId, TreeInfo, TreeUpdate};

const WINDOW_ID: NodeId = NodeId(0);
const TERMINAL_ID: NodeId = NodeId(1);

pub fn placeholder_tree() -> TreeUpdate {
    let mut window = Node::new(Role::Window);
    let mut terminal = Node::new(Role::Terminal);
    terminal.set_label("Hello from TermWindow");
    window.set_children(vec![TERMINAL_ID]);
    window.set_label("Wezterm");
    TreeUpdate {
        nodes: vec![(WINDOW_ID, window), (TERMINAL_ID, terminal)],
        tree: Some(TreeInfo::new(WINDOW_ID)),
        tree_id: TreeId::ROOT,
        focus: TERMINAL_ID,
    }
}
