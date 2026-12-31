
/// 🧺️ Ordered underlays discovered for one viewport.
#[derive(Default, semio_framework_value::RetireOwned)]
struct VisibleUnderlays {
    scan: usize,
    complete: bool,
    queue: BTreeMap<(i32, String), ()>,
    current: Option<String>,
}

/// 🎨️ Incrementally assembled layer visibility and style indices for one reference.
#[derive(Default, semio_framework_value::RetireOwned)]
struct ReferenceLayers {
    next: usize,
    hidden_at: usize,
    found: bool,
    ready: bool,
    styles: Vec<u32>,
    hidden: Vec<u32>,
}
