
/// 🧵️ A partially projected path retained between vector work units.
#[derive(semio_framework_value::RetireOwned)]
struct PendingStroke {
    points: underlays::ReadyPoints,
    low: [f64; 2],
    high: [f64; 2],
    closed: bool,
    colour: Option<[f64; 3]>,
    dashed: bool,
    discarding: bool,
}
