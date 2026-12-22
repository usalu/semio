//! 🪞️ BIM inference case `infer-bim-1-curtain-layout`, Rust adapter (subject role only). The numpy reproduction lives in `🐍️.py` beside this file; this adapter answers the same
//! scenario from `ModelInference` of the very same committed snapshots: `{case: {curtain wall id: layout}}` with the resolved extent, the axis length, the cell edges of both directions,
//! the in-grid overrides, the stray and repeated override ids and the grid lines that were left out. It registers no oracle handler: a subject that re-read the committed expectation
//! would be a self-comparison.
//!
//! The subject half is `sut`-gated because the generated host links this repository's crate only for the subject role.

use semio_repo_test_host::Adapter;

/// 🗂️ The element-solids cases whose curtain walls the scenario lays out.
#[allow(dead_code)]
const CASES: [&str; 2] = ["curtain-grid", "curtain-overrides"];

//#region 🔖️Subject
#[cfg(feature = "sut")]
mod subject {
    use super::CASES;
    use semio_repo_test_host::{parse_json, Context, Outcome};
    use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::io::text::snapshot::decode_model_snapshot_json;

    fn number(value: f64) -> String {
        format!("{value:?}")
    }

    fn numbers(values: &[f64]) -> String {
        format!("[{}]", values.iter().map(|value| number(*value)).collect::<Vec<_>>().join(","))
    }

    fn strings(values: &[String]) -> String {
        format!("[{}]", values.iter().map(|value| format!("\"{value}\"")).collect::<Vec<_>>().join(","))
    }

    /// 🪞️ `{case: {curtain wall id: layout}}` of every case the scenario names.
    pub fn layout(ctx: &Context) -> Result<Outcome, String> {
        let uris = ctx.step_input_uris();
        let mut tables = Vec::new();
        for case in CASES {
            let Some(uri) = uris.iter().find(|uri| uri.trim_end_matches('/').rsplit('/').nth(1).is_some_and(|folder| folder.ends_with(case))) else { continue };
            let text = String::from_utf8(ctx.input_bytes(uri)?).map_err(|error| format!("the committed case {case} is not UTF-8: {error}"))?;
            let document = parse_json(&text)?;
            let snapshot = decode_model_snapshot_json(&document.get("snapshot").ok_or_else(|| format!("the case {case} has no snapshot"))?.to_string())?;
            let inferred = semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::try_with_inference(None, &snapshot, |inferred| inferred.clone()).map_err(|error| error.to_string())?;
            let rows: Vec<String> = inferred
                .curtain_layout
                .iter()
                .map(|(id, layout)| {
                    let overrides: Vec<String> = layout.overrides.iter().map(|cell| format!("{{\"u\":{},\"v\":{},\"id\":\"{}\"}}", cell.u, cell.v, cell.id)).collect();
                    format!(
                        "\"{id}\":{{\"base_z\":{},\"top_z\":{},\"height\":{},\"length\":{},\"area\":{},\"u_panels\":{},\"v_panels\":{},\"u_edges\":{},\"v_edges\":{},\"overrides\":[{}],\"stray\":{},\"repeated\":{},\"ignored_u\":{},\"ignored_v\":{}}}",
                        number(layout.base_z),
                        number(layout.top_z),
                        number(layout.height),
                        number(layout.length),
                        number(layout.area),
                        layout.u_panels,
                        layout.v_panels,
                        numbers(&layout.u_edges),
                        numbers(&layout.v_edges),
                        overrides.join(","),
                        strings(&layout.stray),
                        strings(&layout.repeated),
                        numbers(&layout.ignored_u),
                        numbers(&layout.ignored_v),
                    )
                })
                .collect();
            tables.push(format!("\"{case}\":{{{}}}", rows.join(",")));
        }
        let text = format!("{{{}}}", tables.join(","));
        let projection = parse_json(&text)?;
        Ok(Outcome::with_raw(text.into_bytes(), projection))
    }
}
//#endregion 🔖️Subject

//#region 🔖️Registration
/// 🧭️ Registration entry point the generated host calls; the id is the feature's `@id-*` tag.
pub fn adapter() -> Adapter {
    #[allow(unused_mut)]
    let mut built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    {
        built = built.subject("curtain-layout", subject::layout);
    }
    built
}
//#endregion 🔖️Registration
