//! 📨️ The Puzzle3d texts of the selection messages that no other artifact shares.
use protocol::{RetainedDiagnosticPart as P,RetainedDiagnosticSpec as Spec};
use semio_framework_diagnostic::Severity;

/// 🧾️ No target is selectable.
pub(crate) const UNKNOWN_SPEC:Spec=Spec::with_parts(Severity::Error,"mutation.target-missing",&[P::Text("none of the "),P::Detail(0),P::Text(" target(s) is an unlocked object or target volume")]);
/// 🧾️ Followers and re-derived attractions.
pub(crate) const CASCADE_SPEC:Spec=Spec::with_parts(Severity::Info,"mutation.cascade",&[P::Detail(0),P::Text(" attracted object(s) followed, "),P::Detail(1),P::Text(" attraction(s) re-derived")]);
