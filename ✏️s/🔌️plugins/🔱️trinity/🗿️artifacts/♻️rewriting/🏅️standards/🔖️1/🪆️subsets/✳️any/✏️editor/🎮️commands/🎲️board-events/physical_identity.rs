#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PhysicalIdentity {
    Node,
    Edge,
    Handle,
}

pub(super) fn classify(node: bool, edge: bool, handle: bool) -> Option<PhysicalIdentity> {
    match (node, edge, handle) {
        (true, false, false) => Some(PhysicalIdentity::Node),
        (false, true, false) => Some(PhysicalIdentity::Edge),
        (false, false, true) => Some(PhysicalIdentity::Handle),
        _ => None,
    }
}
