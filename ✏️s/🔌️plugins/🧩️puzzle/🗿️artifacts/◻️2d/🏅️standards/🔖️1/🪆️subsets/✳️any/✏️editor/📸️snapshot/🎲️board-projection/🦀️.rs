use semio_framework_pack_json::Value;

/// 🎲️ Projects the Puzzle document onto the engine's closed `BoardSnapshot` wire schema.
pub fn puzzle2d_board_snapshot_json(snapshot: &Value) -> String {
    let mut board = snapshot.clone();
    if let Some(nodes) = board.get_mut("nodes").and_then(Value::as_array_mut) {
        for node in nodes.iter_mut().filter_map(Value::as_object_mut) {
            node.remove("anchor");
        }
    }
    if let Some(edges) = board.get_mut("edges").and_then(Value::as_array_mut) {
        for edge in edges.iter_mut().filter_map(Value::as_object_mut) {
            for field in ["gap", "shift", "rise", "rotation", "turn", "tilt", "x", "y"] {
                edge.remove(field);
            }
        }
    }
    board.to_string()
}

/// 🧊️ Shared derived board and catalog forms of one immutable play snapshot.
#[derive(Clone, Debug, Default)]
pub struct Puzzle2dBoardProjection(std::sync::Arc<Puzzle2dBoardProjected>);

#[doc(hidden)]
#[derive(Debug, Default)]
pub struct Puzzle2dBoardProjected {
    board: std::sync::OnceLock<String>,
    catalogs: std::sync::OnceLock<Option<(String, Value)>>,
}

impl Puzzle2dBoardProjection {
    pub fn json(&self, snapshot: &Value) -> &str {
        self.0.board.get_or_init(|| puzzle2d_board_snapshot_json(snapshot))
    }
    pub fn is_projected(&self) -> bool { self.0.board.get().is_some() }
    fn catalogs(&self, snapshot: &Value) -> Option<&(String, Value)> {
        self.0.catalogs.get_or_init(|| {
            let json = super::board_kind_catalogs_json_or_inferred(snapshot)?;
            let parsed = semio_framework_pack_json::from_json_str(&json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or(Value::Null);
            Some((json, parsed))
        }).as_ref()
    }
    pub fn kind_catalogs_json(&self, snapshot: &Value) -> Option<&str> { self.catalogs(snapshot).map(|(json, _)| json.as_str()) }
    pub fn kind_catalogs(&self, snapshot: &Value) -> Option<&Value> { self.catalogs(snapshot).map(|(_, parsed)| parsed) }
    pub fn catalogs_resolved(&self) -> bool { self.0.catalogs.get().is_some() }
}

impl semio_framework_value::retirement::RetireOwned for Puzzle2dBoardProjected {
    type RetirementCursor = semio_framework_value::retirement_fields_type!(Option<String>, Option<(String, Value)>);
    fn retirement_seed(self) -> Self::RetirementCursor {
        semio_framework_value::retirement_fields_seed!(self.board.into_inner(), self.catalogs.into_inner().flatten())
    }
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(std::mem::size_of::<Self::RetirementCursor>()) }
    fn controlled_retirement_supported() -> bool { true }
}

impl semio_framework_value::retirement::RetireOwned for Puzzle2dBoardProjection {
    type RetirementCursor = <semio_framework_value::retirement::arc_custody::ArcLease<Puzzle2dBoardProjected> as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_seed(self) -> Self::RetirementCursor {
        semio_framework_value::retirement::RetireOwned::retirement_seed(semio_framework_value::retirement::arc_custody::ArcLease::new(self.0))
    }
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(std::mem::size_of::<Self::RetirementCursor>()) }
    fn controlled_retirement_supported() -> bool { true }
}
