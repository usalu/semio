//! 🧵️ Exact original node source for a retained scalar insertion.

use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedWorkOutcome, ValueError, retained_clone::RetainedCloneRef};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

/// 🧵️ Framework-owned resumable clone, publication, recovery and retirement of an exact node.
pub type ScalarExactNodeStage = semio_framework_replication_retained_field_prep::RetainedFieldPreparation<XmlNode>;

/// 📏️ Quotes the fixed source projection before the framework issues the exact-node clone.
pub fn scalar_exact_node_projection_demand() -> semio_framework_value::RetirementDemand { RetainedCloneRef::<Option<XmlNode>>::projection_demand::<XmlNode>() }

/// 📍️ Projects a verbatim authored node; this does not validate its coordinate or value.
pub fn project_scalar_exact_node<'a>(node: RetainedCloneRef<'a, Option<XmlNode>>, grant: RetainedCloneGrant, maximum_work: u64) -> RetainedWorkOutcome<Option<(RetainedCloneRef<'a, XmlNode>, RetainedCloneProgress)>> {
    node.project_paid(0, 1, maximum_work, grant, |value| RetainedWorkOutcome { result: value.as_ref().ok_or_else(|| ValueError::invariant("scalar insertion has no exact node")), work: 1 })
}
