//! 🔗️ The XLSX OPC mutation helpers.

use super::*;
#[cfg(any(test, feature = "testkit"))] use semio_s_artifact_stdio_zip::opc::{OpcRelationship, OpcTargetMode};
pub use semio_s_artifact_stdio_xlsx_base_opc_diff::{content_type_write_diff, relationship_write_diff, with_package};
pub(crate) use semio_s_artifact_stdio_xlsx_base_opc_diff::{content_type_at, content_type_removal_diff, outcome, relationship_at, relationship_removal_diff};

/// 🧪️ The package of `snapshot` with an external root relationship `rIdDemoExternal` and an unused extension default `zzdemo` added: the entries the demo cases remove.
#[cfg(any(test, feature = "testkit"))]
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn with_demo_entries(mut snapshot: XlsxSnapshot) -> XlsxSnapshot {
    let external = OpcRelationship { id: "rIdDemoExternal".into(), rel_type: "http://example.invalid/relationships/demo".into(), target: "https://example.invalid/demo".into(), target_mode: OpcTargetMode::External };
    let owned: Vec<OpcRelationship> = snapshot.opc.relationships.relationships("").into_iter().flatten().cloned().chain(std::iter::once(external)).collect();
    snapshot.opc.relationships.replace_owner(String::new(), owned);
    snapshot.opc.content_types.defaults.push(("zzdemo".into(), "application/x-semio-demo".into()));
    snapshot
}

/// 🧪️ One representative case per OPC-layer kind, in declaration order, valid on a fixture carrying [`with_demo_entries`].
#[cfg(any(test, feature = "testkit"))]
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn demo_cases() -> Vec<XlsxMutation> {
    vec![
        XlsxMutation::SetRelationship(set_relationship::SetRelationship { owner: String::new(), id: "rIdDemoAdded".into(), rel_type: "http://example.invalid/relationships/added".into(), target: "https://example.invalid/added".into(), external: true, index: Some(0) }),
        XlsxMutation::RemoveRelationship(remove_relationship::RemoveRelationship { owner: String::new(), id: "rIdDemoExternal".into() }),
        XlsxMutation::SetContentType(set_content_type::SetContentType { is_override: false, name: "zzadded".into(), content_type: "application/x-semio-demo".into(), index: Some(0) }),
        XlsxMutation::RemoveContentType(remove_content_type::RemoveContentType { is_override: false, name: "zzdemo".into() }),
    ]
}
