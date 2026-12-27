//! 🦀️ glTF 2.0 `🎞️animation` subset mutation case — Rust adapter. Covers the 4 kinds
//! `../../🔮️oracles/🔣️.json`'s `gltf-2-0-animation` catalog declares: `create-animation`,
//! `delete-animation`, `move-animation`, `reorder-animations`. Every leaf's own `apply()`
//! (`../../../♾️any/🧬️schema/🧬️mutations/🎞️animation/{🌱️create,🗑️delete,🚚️move,🔀️reorder}/🦀️.rs`)
//! stays physically owned by `♾️any` — `validate_mutation_leaf_source` requires the exact registered
//! domain/operation owner beneath its aggregate mutation root, so this case reaches it by import. The
//! oracle performs every kind by independent GLB/JSON-tree manipulation (`../../../♾️any/
//! 🔮️oracles/🦀️.rs`, extended with these 4 kinds by this same change); the subject fully parses
//! each kind's own committed fixture into `GltfSnapshot` via `parse_gltf_document` and re-serializes
//! with `serialize_gltf_document` alone, dispatching through each leaf's own typed `apply()`
//! function directly. `delete-animation`'s inverse is special-cased on both sides (see the feature
//! file's own doc comment and `undo_delete_animation`), same shape `🦴️skin`'s adapter already
//! established for `delete-skin`.

use semio_repo_test_host::{Adapter, Context, Json, Outcome};
use semio_s_artifact_stdio_gltf_test_oracle::standards::v2_0::subsets::any::{oracle_apply_mutation, project_gltf, undo_delete_animation};
use semio_repo_test_host::law::{inverse_restores_within, mutation_is_observable_within};


//#region 🔖️Input
/// 🧫️ Each kind declares its own committed `⬅️before.gltf` fixture coordinate below, shared
/// against this case's own owner — `shared://` resolves there since `🧪️tests` sits directly under
/// `🎞️animation`). Copies into the work directory; the committed fixture itself is never written to.
fn mutable_input(ctx: &Context, kind: &str) -> Result<Vec<u8>, String> {
    let uri = match kind {
        "create-animation" => "shared://🌱️create-animation-applied/⬅️before.gltf",
        "delete-animation" => "shared://🗑️delete-animation-applied/⬅️before.gltf",
        "move-animation" => "shared://🚚️move-animation-applied/⬅️before.gltf",
        "reorder-animations" => "shared://🔀️reorder-animations-applied/⬅️before.gltf",
        other => return Err(format!("unknown animation fixture kind: {other}")),
    };
    let copy = ctx.copy_input(uri, Some("input.gltf"))?;
    std::fs::read(&copy).map_err(|error| error.to_string())
}
//#endregion 🔖️Input

//#region 🔖️JsonBuild
fn json_obj(entries: Vec<(&str, Json)>) -> Json {
    Json::Object(entries.into_iter().map(|(key, value)| (key.to_string(), value)).collect())
}
fn json_num(value: f64) -> Json {
    Json::Number(value)
}
fn json_arr(values: Vec<f64>) -> Json {
    Json::Array(values.into_iter().map(Json::Number).collect())
}
fn json_spec(kind: &str, params: Json) -> Json {
    json_obj(vec![("kind", Json::String(kind.to_string())), ("params", params)])
}
//#endregion 🔖️JsonBuild

//#region 🔖️Profile
/// 📏️ Mirrors `../../../♾️any/🧪️tests/🧊️mutate-gltf-2-0/🦀️.rs`'s own `GLTF_WRITER_FREEDOM` — the
/// SAME `semantic-gltf-v1` profile this case is measured under.
const GLTF_WRITER_FREEDOM: &[&str] = &["byteLength", "fileSize", "generator", "copyright"];
//#endregion 🔖️Profile

//#region 🔖️Inverse
/// ↩️ The semantically correct inverse spec for `create-animation`/`move-animation`/
/// `reorder-animations` against each kind's committed `⬅️before.gltf` selected by
/// `mutable_input` — computed independently since the oracle role must not link the
/// subject crate. `delete-animation` has no entry here: its inverse is special-cased in both
/// `mutate_oracle`/`inverse_oracle` below and the subject module, via `undo_delete_animation` — see
/// the feature file's own doc comment for why.
fn inverse_spec(kind: &str) -> Json {
    match kind {
        "create-animation" => json_spec("delete-animation", json_obj(vec![("index", json_num(1.0))])),
        "move-animation" => json_spec("move-animation", json_obj(vec![("index", json_num(0.0)), ("position", json_num(1.0))])),
        "reorder-animations" => json_spec("reorder-animations", json_obj(vec![("order", json_arr(vec![1.0, 0.0]))])),
        other => json_spec(other, json_obj(vec![])),
    }
}
//#endregion 🔖️Inverse

//#region 🔖️Oracle
fn mutate_oracle(ctx: &Context) -> Result<Outcome, String> {
    let spec = ctx.doc_json()?;
    let kind = spec.str("kind");
    let input = mutable_input(ctx, &kind)?;
    let bytes = oracle_apply_mutation(&input, &spec)?;
    let projection = project_gltf(&bytes)?;
    mutation_is_observable_within(&kind, &projection, &project_gltf(&input)?, &[], GLTF_WRITER_FREEDOM, 0.0)?;
    Ok(Outcome::with_raw(bytes, projection))
}

/// ↩️ The inverse law, asserted HERE rather than deferred to the parity phase — see
/// `../../../♾️any/🧪️tests/🧊️mutate-gltf-2-0/🦀️.rs`'s identical structure for the artifact-root case.
/// `delete-animation` is special-cased through `undo_delete_animation` (the original document's own
/// real content, not a same-shaped substitute) rather than the generic `inverse_spec` dispatch.
fn inverse_oracle(ctx: &Context) -> Result<Outcome, String> {
    let spec = ctx.doc_json()?;
    let kind = spec.str("kind");
    let input = mutable_input(ctx, &kind)?;
    let mutated = oracle_apply_mutation(&input, &spec)?;
    let restored = if kind == "delete-animation" { undo_delete_animation(&mutated, &input)? } else { oracle_apply_mutation(&mutated, &inverse_spec(&kind))? };
    let projection = project_gltf(&restored)?;
    inverse_restores_within(&kind, &projection, &project_gltf(&input)?, GLTF_WRITER_FREEDOM, 0.0)?;
    Ok(Outcome::with_raw(restored, projection))
}
//#endregion 🔖️Oracle

//#region 🔖️Subject
#[cfg(feature = "sut")]
mod subject {
    use super::mutable_input;
    use semio_repo_test_host::{Context, Json, Outcome};
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::parse_gltf_document;
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::export::serialize_gltf_document;
    use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::io::text::mutations::apply_gltf_mutation;
    use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::mutations::create_animation;
    use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::mutations::delete_animation;
    use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::mutations::move_animation;
    use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::mutations::reorder_animations;
use semio_s_artifact_stdio_gltf::standards::v2_0::subsets::any::gltf_inverse_restored_document;
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;
    use semio_s_artifact_stdio_gltf_test_oracle::standards::v2_0::subsets::any::project_gltf;

    //#region 🔖️Params
    fn num(params: &Json, key: &str) -> Result<usize, String> {
        match params.get(key) {
            Some(Json::Number(value)) => Ok(*value as usize),
            _ => Err(format!("missing or non-numeric `{key}`")),
        }
    }
    fn order(params: &Json, key: &str) -> Result<Vec<usize>, String> {
        match params.get(key) {
            Some(Json::Array(items)) => items
                .iter()
                .map(|item| match item {
                    Json::Number(value) => Ok(*value as usize),
                    _ => Err(format!("`{key}` must hold only numbers")),
                })
                .collect(),
            _ => Err(format!("missing or non-array `{key}`")),
        }
    }
    //#endregion 🔖️Params

    //#region 🔖️Dispatch
    /// 📐️ Full parse → typed leaf mutation through the central applier → re-serialize from the model alone — the
    /// no-byte-pass-through rule this wave exists to enforce. Dispatches through each of the 4
    /// leaves' own real `apply()` directly, same shape `🎥️camera`'s/`🦴️skin`'s adapters already
    /// established.
    fn apply_kind(before: &GltfSnapshot, kind: &str, params: &Json) -> Result<GltfSnapshot, String> {
        match kind {
            "create-animation" => apply_gltf_mutation(before, &create_animation::mutation(create_animation::GltfCreateAnimationPayload { restoring: false, position: num(params, "position")?, animation: None })),
            "delete-animation" => apply_gltf_mutation(before, &delete_animation::mutation(delete_animation::GltfDeleteAnimationPayload { index: num(params, "index")? })),
            "move-animation" => apply_gltf_mutation(before, &move_animation::mutation(move_animation::GltfMoveAnimationPayload { index: num(params, "index")?, position: num(params, "position")? })),
            "reorder-animations" => apply_gltf_mutation(before, &reorder_animations::mutation(reorder_animations::GltfReorderAnimationsPayload { order: order(params, "order")? })),
            other => Err(format!("unrecognised mutation kind {other:?}")),
        }
    }

    //#endregion 🔖️Dispatch

    //#region 🔖️Handlers
    pub fn mutate(ctx: &Context) -> Result<Outcome, String> {
        let spec = ctx.doc_json()?;
        let kind = spec.str("kind");
        let input = mutable_input(ctx, &kind)?;
        let before = parse_gltf_document(&input)?;
        let empty = Json::Object(Vec::new());
        let params = spec.get("params").unwrap_or(&empty);
        let after = apply_kind(&before, &kind, params)?;
        let bytes = serialize_gltf_document(&after);
        if bytes == input {
            return Err("byte pass-through: output is bit-identical to the input".to_string());
        }
        let projection = project_gltf(&bytes)?;
        actual(ctx, bytes, projection)
    }

    /// 📦️ The produced document as the `actual-gltf` artifact the `gltf-2-0-three-compare-v1` pipeline reads.
    fn actual(ctx: &Context, bytes: Vec<u8>, projection: Json) -> Result<Outcome, String> {
        let path = ctx.artifact("actual-gltf", "actual.gltf")?;
        std::fs::write(&path, &bytes).map_err(|error| error.to_string())?;
        Ok(Outcome::with_raw(bytes, projection).artifact("actual-gltf", &path, "model/gltf+json"))
    }

    /// ↩️ The production inverse, never a hand-written one: `gltf_inverse_restored_document` applies the row's mutation and
    /// replays that mutation's OWN computed `inverse(base)` through the production codec, and three's GLTFLoader then
    /// judges the restored document against the committed `⬅️before.gltf`.
    pub fn inverse(ctx: &Context) -> Result<Outcome, String> {
        let spec = ctx.doc_json()?;
        let kind = spec.str("kind");
        let input = mutable_input(ctx, &kind)?;
        let empty = Json::Object(Vec::new());
        let bytes = gltf_inverse_restored_document(&input, &kind, &spec.get("params").unwrap_or(&empty).to_string())?;
        let projection = project_gltf(&bytes)?;
        actual(ctx, bytes, projection)
    }
    //#endregion 🔖️Handlers
}
//#endregion 🔖️Subject

//#region 🔖️Registration
/// 🧭️ Registration entry point the generated host calls.
pub fn adapter() -> Adapter {
    let mut built = Adapter::new("rust");
    built = built.oracle("mutate", mutate_oracle).oracle("inverse", inverse_oracle);
    #[cfg(feature = "sut")]
    {
        built = built.subject("mutate", subject::mutate).subject("inverse", subject::inverse);
    }
    built
}
//#endregion 🔖️Registration
