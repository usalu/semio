use semio_framework_pack_json::Value;

pub use semio_s_artifact_puzzle_2d_snapshot::standards::v1::subsets::any::schema::snapshot::board::puzzle2d_board_snapshot_json;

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
            let catalogs = super::board_kind_catalogs_or_inferred(snapshot)?;
            Some((catalogs.to_string(), catalogs))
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
