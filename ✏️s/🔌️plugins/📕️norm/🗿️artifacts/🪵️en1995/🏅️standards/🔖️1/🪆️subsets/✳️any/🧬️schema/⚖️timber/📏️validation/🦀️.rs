//! 📏️ EN 1995 input bounds and gap validation.
pub use semio_s_plugin_norm_compliance::incremental_evaluation::Scope;
pub use semio_s_plugin_norm_compliance::{AnnexChoice, CheckBuilder, CheckReport, CheckResult, ClauseId, LocalizedCopy, Quantity, QuantityKind, Remedy, Station, SubjectRef};
pub use semio_s_artifact_norm_en1995_model::{Bracing, BracingKind, BracingProduct, CaseRow, CharacteristicAction, ConnectionAction, Cutout, CutoutFace, CutoutKind, Deck, Diaphragm, DiaphragmKind, DiaphragmMethod, En1995Snapshot, Fastener, Floor, LaminationProduct, LayerOrientation, MemberRole, Panel, PanelLayer, Placement, PrestressBarProduct, SupportType, Taper, TaperKind, TensionSide, TimberConnection, TimberMember, TimberProduct, TimberProperties, Truss, TrussKind};
pub use semio_s_artifact_norm_en1995_kernel::*;
pub fn loc(en: &str, de: &str) -> LocalizedCopy {
    LocalizedCopy::new(en, de)
}
pub fn member_subject(m: &TimberMember, leaf: &str) -> SubjectRef {
    SubjectRef::new(&m.id, format!("members[id={}].{leaf}", m.id), loc(&m.label_en, &m.label_de))
}
pub fn case_subject(c: &CaseRow, leaf: &str) -> SubjectRef {
    SubjectRef::new(&c.id, format!("cases[id={}].{leaf}", c.id), loc(&c.label_en, &c.label_de))
}
pub fn conn_subject(c: &TimberConnection, leaf: &str) -> SubjectRef {
    SubjectRef::new(&c.id, format!("connections[id={}].{leaf}", c.id), loc(&c.label_en, &c.label_de))
}

#[path = "../📏️input-bounds/🦀️.rs"] pub mod input_bounds;
#[path = "../🕳️input-gaps/🦀️.rs"] pub mod input_gaps;
