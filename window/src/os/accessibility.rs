use crate::wayland::WaylandConnection;
use crate::WindowEvent;
use accesskit::{ActionHandler, ActionRequest, ActivationHandler, DeactivationHandler, TreeUpdate};
use accesskit_unix::Adapter;

#[derive(Clone, Copy)]
struct Handlers {
    window_id: usize,
}

impl Handlers {
    // Tell the app that a screen reader started or stopped.
    // Called on the adapter's thread
    fn send(&self, active: bool) {
        WaylandConnection::with_window_inner(self.window_id, move |inner| {
            inner
                .events
                .dispatch(WindowEvent::AccessibilityActive(active));
            Ok(())
        });
    }
}

impl ActivationHandler for Handlers {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        self.send(true);
        None
    }
}

impl ActionHandler for Handlers {
    fn do_action(&mut self, _request: ActionRequest) {}
}

impl DeactivationHandler for Handlers {
    fn deactivate_accessibility(&mut self) {
        self.send(false);
    }
}

pub(crate) fn new_adapter(window_id: usize) -> Adapter {
    let handlers = Handlers { window_id };
    Adapter::new(handlers, handlers, handlers)
}
