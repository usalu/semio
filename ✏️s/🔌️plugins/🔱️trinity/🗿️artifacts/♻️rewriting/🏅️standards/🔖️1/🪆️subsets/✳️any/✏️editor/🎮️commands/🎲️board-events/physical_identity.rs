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

pub(super) fn first_by_id<'a, T>(items: &'a [T], id: impl Fn(&'a T) -> &'a str) -> std::collections::HashMap<&'a str, &'a T> {
    let mut index = std::collections::HashMap::with_capacity(items.len());
    for item in items {
        index.entry(id(item)).or_insert(item);
    }
    index
}
