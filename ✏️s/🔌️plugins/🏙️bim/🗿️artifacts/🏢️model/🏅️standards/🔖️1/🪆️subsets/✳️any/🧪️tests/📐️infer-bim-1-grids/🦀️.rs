//! 📐️ BIM inference case `infer-bim-1-grids`, Rust adapter (subject role only). The shapely and numpy reproduction lives in `🐍️.py` beside this file; this adapter answers the same scenario
//! from `ModelInference` of the very same committed snapshots: `{case: {storey: {grid line id: {line, bubbles, labels}}}}` read from the primitives of the plan of every storey. It registers
//! no oracle handler: a subject that re-read the committed expectation would be a self-comparison.
//!
//! The subject half is `sut`-gated because the generated host links this repository's crate only for the subject role.

use semio_repo_test_host::Adapter;

//#region 🔖️Subject
#[cfg(feature = "sut")]
mod subject {
    use semio_repo_test_host::{parse_json, Context, Outcome};
    use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::io::text::snapshot::decode_model_snapshot_json;

    fn number(value: f64) -> String {
        format!("{value:?}")
    }

    /// 🗂️ The `family/case` a committed snapshot belongs to: the two folders above its `📸️snapshot` folder.
    fn case_of(uri: &str) -> Option<String> {
        let mut parts = uri.trim_end_matches('/').rsplit('/');
        let (_, folder, case, family) = (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
        (folder == "📸️snapshot").then(|| format!("{family}/{case}"))
    }

    /// 📐️ `{case: {storey: {grid line id: primitives}}}` of every snapshot the scenario names.
    pub fn plan(ctx: &Context) -> Result<Outcome, String> {
        let mut tables = Vec::new();
        for uri in ctx.step_input_uris() {
            let Some(case) = case_of(&uri) else { continue };
            let snapshot = decode_model_snapshot_json(&String::from_utf8(ctx.input_bytes(&uri)?).map_err(|error| format!("the committed snapshot {case} is not UTF-8: {error}"))?)?;
            let inferred = semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::try_with_inference(None, &snapshot, |inferred| inferred.clone()).map_err(|error| error.to_string())?;
            let mut storeys = Vec::new();
            for (storey_id, storey) in &snapshot.storeys {
                let Some(drawn) = inferred.plan_linework.get(storey_id) else { continue };
                let mut grids = Vec::new();
                for (id, grid) in snapshot.grids.iter().filter(|(_, grid)| grid.building == storey.building) {
                    let Some(line) = drawn.polylines.iter().find(|polyline| polyline.id == format!("{id}/GridLine/0")) else { continue };
                    let (first, last) = (line.vertices[0], line.vertices[line.vertices.len() - 1]);
                    let bubbles: Vec<String> = (0..2)
                        .filter_map(|index| drawn.polylines.iter().find(|polyline| polyline.id == format!("{id}/GridBubble/{index}")))
                        .map(|bubble| {
                            let (a, b) = (bubble.vertices[0], bubble.vertices[1]);
                            format!("{{\"x\":{},\"y\":{},\"radius\":{}}}", number((a.x + b.x) / 2.0), number((a.y + b.y) / 2.0), number((a.x - b.x).hypot(a.y - b.y) / 2.0))
                        })
                        .collect();
                    let labels: Vec<String> = (0..2)
                        .filter_map(|index| drawn.texts.iter().find(|text| text.id == format!("{id}/GridLabel/{index}")))
                        .map(|text| format!("{{\"x\":{},\"y\":{},\"text\":\"{}\"}}", number(text.x), number(text.y), text.label))
                        .collect();
                    grids.push(format!(
                        "\"{id}\":{{\"line\":{{\"x0\":{},\"y0\":{},\"x1\":{},\"y1\":{},\"length\":{}}},\"bubbles\":[{}],\"labels\":[{}]}}",
                        number(first.x),
                        number(first.y),
                        number(last.x),
                        number(last.y),
                        number((last.x - first.x).hypot(last.y - first.y)),
                        bubbles.join(","),
                        labels.join(",")
                    ));
                }
                if !grids.is_empty() {
                    storeys.push(format!("\"{storey_id}\":{{{}}}", grids.join(",")));
                }
            }
            tables.push(format!("\"{case}\":{{{}}}", storeys.join(",")));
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
        built = built.subject("grids-plan", subject::plan);
    }
    built
}
//#endregion 🔖️Registration
