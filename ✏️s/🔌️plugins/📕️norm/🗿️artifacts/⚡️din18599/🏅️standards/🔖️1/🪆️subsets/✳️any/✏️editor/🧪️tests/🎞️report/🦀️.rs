//! 🎞️ Editor report export: `report:out` dumps the computed check report.

pub use semio_s_artifact_norm_din18599_editor::*;

#[path = "."]
pub(crate) mod unit_tests {
    #[path = "../🧰️context/🦀️.rs"]
    pub(crate) mod context;
}

use crate::unit_tests::context;
use semio_plugin::PluginApp;

/// 🎞️ `report:out` dumps the currently computed `CheckReport` as a `Structured` media payload.
#[semio_framework_async_macros::async_test]
async fn report_out_exports_the_computed_check_report() {
    let mut app = context::app_with_registry().await;
    let media = ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::export_fixture_media(&mut app.0, "report:out", app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close)).expect("export report:out");
    let semio_plugin::MediaPayload::Structured { schema, json } = media.payload else { panic!("expected a structured payload") };
    assert_eq!(schema, semio_s_plugin_norm_app_surface::artifact_kind_id(VARIANT));
    let value: serde_json::Value = serde_json::from_str(&json).expect("report json parses");
    let checks = value.get("checks").and_then(|c| c.as_array()).expect("checks array");
    assert!(!checks.is_empty());
    let summary = value.get("summary").expect("summary");
    let count = |key: &str| summary.get(key).and_then(|v| v.as_u64()).expect("summary count");
    assert_eq!((count("fail"), summary.get("complies").and_then(|v| v.as_bool())), (0, Some(false)), "nothing fails, and open rows keep the report from complying");
    assert!(count("unverified") > 0);
    let ids: Vec<&str> = checks.iter().filter_map(|c| c.get("id").and_then(|v| v.as_str())).collect();
    assert!(ids.iter().any(|id| *id == "din18599.geg.ht-prime"), "ids={ids:?}");
    assert!(ids.iter().any(|id| *id == "din18599.geg.qp"), "ids={ids:?}");
    let ht = checks.iter().find(|c| c.get("id").and_then(|v| v.as_str()) == Some("din18599.geg.ht-prime")).expect("ht-prime check");
    let qty_val = |q: &serde_json::Value| q.get("value").or_else(|| q.get("Value")).and_then(|v| v.as_f64());
    let computed = ht.get("computed").and_then(qty_val).expect("ht computed");
    let limit = ht.get("limit").and_then(qty_val).expect("ht limit");
    assert!(computed > 0.0 && limit > 0.0, "computed={computed} limit={limit}");
    assert!(computed <= limit + 1e-6, "default subject must pass H′T gate");
    context::close(&mut app);
}
