//! 🚧️ BIM inference case `infer-bim-1-railings`, Rust adapter (subject role only). The shapely reproduction lives in `🐍️.py` beside this file; this adapter answers the same scenario from
//! `ModelInference` of the very same committed snapshot: `{case: {railing id: row | null}}` with the length of the path, the height, the number of balusters and the area of one side of
//! the infill of every railing with a solid. It registers no oracle handler: a subject that re-read the committed expectation would be a self-comparison.
//!
//! The subject half is `sut`-gated because the generated host links this repository's crate only for the subject role.

use semio_repo_test_host::Adapter;

/// 🗂️ The element-solids cases whose railings the scenario takes off.
#[allow(dead_code)]
const CASES: [&str; 1] = ["railings-posts"];

//#region 🔖️Subject
#[cfg(feature = "sut")]
mod subject {
    use super::CASES;
    use semio_repo_test_host::{parse_json, Context, Outcome};
    use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::io::text::snapshot::decode_model_snapshot_json;

    fn number(value: f64) -> String {
        format!("{value:?}")
    }

    /// 🚧️ `{case: {railing id: row | null}}` of every case the scenario names.
    pub fn takeoff(ctx: &Context) -> Result<Outcome, String> {
        let uris = ctx.step_input_uris();
        let mut tables = Vec::new();
        for case in CASES {
            let Some(uri) = uris.iter().find(|uri| uri.trim_end_matches('/').rsplit('/').nth(1).is_some_and(|folder| folder.ends_with(case))) else { continue };
            let text = String::from_utf8(ctx.input_bytes(uri)?).map_err(|error| format!("the committed case {case} is not UTF-8: {error}"))?;
            let document = parse_json(&text)?;
            let snapshot = decode_model_snapshot_json(&document.get("snapshot").ok_or_else(|| format!("the case {case} has no snapshot"))?.to_string())?;
            let inferred = semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::try_with_inference(None, &snapshot, |inferred| inferred.clone()).map_err(|error| error.to_string())?;
            let mut rows = Vec::new();
            for (id, railing) in &snapshot.railings {
                let (Some(_), Some(quantity)) = (inferred.element_solids.get(id).filter(|solid| !solid.is_empty()), inferred.quantities.elements.get(id)) else {
                    rows.push(format!("\"{id}\":null"));
                    continue;
                };
                rows.push(format!("\"{id}\":{{\"length\":{},\"height\":{},\"balusters\":{},\"surface_area\":{}}}", number(quantity.length), number(railing.height), quantity.balusters, number(quantity.surface_area)));
            }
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
        built = built.subject("railings-takeoff", subject::takeoff);
    }
    built
}
//#endregion 🔖️Registration
