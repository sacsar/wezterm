use accesskit::{ActionHandler, ActionRequest, ActivationHandler, DeactivationHandler, Node, NodeId, Role, TreeId, TreeInfo, TreeUpdate};
use accesskit_unix::Adapter;

const WINDOW_ID: NodeId = NodeId(0);
const TERMINAL_ID: NodeId = NodeId(1);

struct Handlers {}

impl ActivationHandler for Handlers {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        Some(initial_tree())
    }
}

impl ActionHandler for Handlers {
    fn do_action(&mut self, _request: ActionRequest){}
}

impl DeactivationHandler for Handlers {
    fn deactivate_accessibility(&mut self) {
    }
}

pub(crate) fn new_adapter() -> Adapter {
    Adapter::new(Handlers {}, Handlers{}, Handlers{})
}

fn initial_tree() -> TreeUpdate {
    let mut window = Node::new(Role::Window);
    let mut terminal = Node::new(Role::Terminal);
    terminal.set_label("Terminal");
    window.set_children(vec![TERMINAL_ID]);
    window.set_label("Wezterm");
    TreeUpdate {nodes: vec![(WINDOW_ID, window), (TERMINAL_ID, terminal)], tree: Some(TreeInfo::new(WINDOW_ID)), tree_id: TreeId::ROOT, focus: TERMINAL_ID}
}