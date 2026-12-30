/// 🌲️ A bounded structure reading and whether its traversal was truncated.
pub struct StructureScan {
    pub tagged: bool,
    pub figures: Vec<Figure>,
    pub limited: bool,
}

/// 🔎️ Read tagging and figures from one object graph.
pub fn structure_scan(snapshot: &PdfSnapshot) -> StructureScan {
    let graph = Graph::new(snapshot);
    let Some((holder, top)) = root(snapshot, &graph) else { return StructureScan { tagged: false, figures: Vec::new(), limited: false } };
    let kids = entry(top, "K");
    let tagged = kids.and_then(|kids| graph.resolve(kids)).is_some_and(|kids| !matches!(kids, PdfObject::Array(items) if items.is_empty()));
    let pages = page_indices(snapshot, &graph);
    let mut roles = HashMap::new();
    if let Some(entries) = entry(top, "RoleMap").and_then(|map| graph.resolve(map)).and_then(dictionary) {
        roles.extend(entries.iter().filter_map(|entry| name(Some(&entry.value)).map(|role| (entry.key.as_str(), role))));
    }
    let mut walk = Walk { graph, roles, pages, seen: HashSet::new(), visited: 0, figures: Vec::new() };
    let owner = holder.map(|object| ElementKey { object, path: Vec::new() });
    let limited = kids.is_some_and(|kids| walk.kids(kids, owner.as_ref(), None, None));
    StructureScan { tagged, figures: walk.figures, limited }
}
