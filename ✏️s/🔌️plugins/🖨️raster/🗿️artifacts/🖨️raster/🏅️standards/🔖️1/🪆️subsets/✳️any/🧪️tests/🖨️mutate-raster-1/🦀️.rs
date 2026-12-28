//! 🖨️ Raster mutation differential subject; the Python reference checks the same tree or pixel projection.

use semio_repo_test_host::Adapter;

//#region 🔖️Kinds
/// 🏷️ Mirrors `KINDS` in
/// `../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🦀️.rs` — duplicated, not
/// imported, because the oracle-only build must not link the subject crate. The contract's
/// mutation-coverage gate keeps this list honest against the catalog and
/// `kinds_match_the_enum_and_the_catalog` in that production file keeps it honest against the enum.
const KINDS: &[&str] = &[
    "create-layer",
    "delete-layer",
    "ungroup-layer",
    "reorder-layers",
    "rename-layer",
    "change-layer-visible",
    "change-layer-locked",
    "change-layer-opacity",
    "change-layer-blend-mode",
    "move-layer",
    "resize-layer",
    "change-layer-adjustment-kind",
    "add-layer-asset",
    "remove-layer-asset",
    "change-layer-pixels",
    "change-layer-adjustment-parameter",
    "change-layer-mask",
    "change-layer-transform",
    "change-canvas",
    "change-guides",
    "change-layer-clipping",
    "change-layer-content",
    "change-layer-style",
    "change-layer-alpha-locked",
];

/// 👁️ Kinds whose committed specification vector declares NO movement — a refusal or an accepted
/// no-op — so the observability law must not be claimed for them. Each one is named in
/// `component.feature`'s description with the reason, and each is still asserted, through
/// [`DECLARED_CODE`], to raise exactly the diagnostic its leaf declares.
const UNOBSERVABLE: &[&str] = &["add-layer-asset", "remove-layer-asset"];

/// 🚨️ The diagnostic code a declared no-op or refusal must raise, from the leaf's own committed
/// `🎯️outcome/🔣️.json`. A vector that stopped raising it would otherwise be
/// indistinguishable from a mutation that quietly did nothing. Read only by the subject role —
/// the oracle role answers with the committed after-document, which already IS the declared outcome.
#[cfg(feature = "sut")]
const DECLARED_CODE: &[(&str, &str)] = &[("remove-layer-asset", "mutation.target-missing"), ("add-layer-asset", "mutation.no-op")];

//#endregion 🔖️Kinds

//#region 🔖️Fixtures
/// 🚨️ The diagnostic code a declared no-op or refusal must raise, from the leaf's own committed
/// `🎯️outcome/🔣️.json`. A vector that stopped raising it would otherwise be
/// indistinguishable from a mutation that quietly did nothing. The three snapshot and mutation files
/// themselves are read through the plan's declared fixtures instead, so both implementations read
/// the SAME bytes and neither holds a transcription that could drift from what the other one read.
#[cfg(feature = "sut")]
fn declared_code(kind: &str) -> Option<&'static str> {
    DECLARED_CODE.iter().find(|(name, _)| *name == kind).map(|(_, code)| *code)
}
//#endregion 🔖️Fixtures

//#region 🔖️Subject
#[cfg(feature = "sut")]
mod subject {
    use semio_repo_test_host::{parse_json, Context, Json, Outcome};
    use semio_s_artifact_raster_raster_mutations::text::{apply_raster_mutation_json,undo_raster_mutation_json};

    use semio_s_artifact_raster_raster_model::io::text::snapshot::{round_trip_raster_dsl};
    use semio_repo_test_host::law;

    //#region 🔖️Plan
    /// 📥️ Splits a bridge answer into the resulting document and the diagnostic codes it raised.
    fn answer(text: &str) -> Result<(Json, Vec<String>), String> {
        let value = parse_json(text)?;
        let document = value.get("snapshot").cloned().ok_or_else(|| "the bridge answer carries no snapshot".to_string())?;
        let codes = value
            .array("messages")
            .iter()
            .map(|code| match code {
                Json::String(text) => text.clone(),
                other => other.to_string(),
            })
            .collect();
        Ok((document, codes))
    }

    /// 🧫️ The one declared fixture URI of this scenario's steps containing `needle`.
    fn uri_in(ctx: &Context, needle: &str) -> Result<String, String> {
        ctx.scenario
            .steps
            .iter()
            .flat_map(|(_, text)| text.split_whitespace())
            .find(|token| (token.starts_with("asset://") || token.starts_with("shared://🖨️mutate-raster-1/") || token.starts_with("shared://")) && token.contains(needle))
            .map(|token| token.to_string())
            .ok_or_else(|| format!("scenario {} declares no fixture URI containing {needle:?}", ctx.scenario.id))
    }

    /// 🧫️ The declared fixture's bytes as UTF-8 text.
    fn fixture_text(ctx: &Context, needle: &str) -> Result<String, String> {
        let uri = uri_in(ctx, needle)?;
        String::from_utf8(ctx.input_bytes(&uri)?).map_err(|error| format!("the declared fixture {uri} is not UTF-8: {error}"))
    }

    /// 🚨️ A declared no-op or refusal must raise exactly the code its leaf's committed outcome names.
    fn raised(kind: &str, codes: &[String]) -> Result<(), String> {
        match super::declared_code(kind) {
            None => Ok(()),
            Some(code) if codes.iter().any(|raised| raised == code) => Ok(()),
            Some(code) => Err(format!("spec-vector-{kind}: the committed vector declares the diagnostic {code:?}, but applying it raised {codes:?}")),
        }
    }
    //#endregion 🔖️Plan

    //#region 🔖️Handlers
    /// 🖼️ Applies typed asset edits with the authored image held by its original owner.
    pub fn asset(kind: &'static str, inverse: bool) -> impl Fn(&Context) -> Result<Outcome, String> {
        move |ctx| {
            use semio_os_kernel::Mutation;
            use semio_os_kernel::__value::RetainedCloneGrant;
            use semio_s_artifact_raster_raster_model::{RasterImagePayload, SemioImageSnapshot};
            use semio_s_artifact_raster_raster_mutations::{inverse_raster_mutation, RasterMutation, text::{bridge_decode_pair, bridge_step, bridge_render, retire_bridge_snapshot}};
            use semio_s_artifact_raster_raster_mutations_pixels::{add_layer_asset::AddLayerAsset, remove_layer_asset::RemoveLayerAsset};
            let before = fixture_text(ctx, "🔣️.snapshot.json")?;
            let image_text = fixture_text(ctx, "🎞️.wordmark.json")?;
            if kind == "add-layer-asset" {
                let request = parse_json(ctx.doc_string()?)?;
                let asset = request.get("asset").ok_or_else(|| "asset payload missing".to_string())?;
                if let Some(first) = law::divergence(asset, &parse_json(&image_text)?) { return Err(format!("image fixture differs: {first}")); }
            }
            let image: SemioImageSnapshot = semio_framework_pack_json::from_json_str(&image_text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())?;
            let grant = RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 128 };
            let payload = RasterImagePayload::from_owned(image, grant).result.map_err(|(error, _)| error.to_string())?.0;
            let add = RasterMutation::AddLayerAsset(AddLayerAsset { asset_id: "semio-wordmark".into(), asset: payload });
            let (mut base, dummy) = match bridge_decode_pair(&before, r#"{"mutation":"changeLayerVisible","layerId":"brighten","newVisible":true}"#) {
                Ok(pair) => pair, Err(error) => { Mutation::retire_cold(add); return Err(error); }
            };
            Mutation::retire_cold(dummy);
            let mutation = if kind == "remove-layer-asset" {
                let seeded = bridge_step(&base, &add);
                Mutation::retire_cold(add);
                let (next, codes) = match seeded { Ok(pair) => pair, Err(error) => { retire_bridge_snapshot(base); return Err(error); } };
                retire_bridge_snapshot(base);
                if !codes.is_empty() { retire_bridge_snapshot(next); return Err(format!("seed: {codes:?}")); }
                base = next;
                RasterMutation::RemoveLayerAsset(RemoveLayerAsset { asset_id: "semio-wordmark".into() })
            } else { add };
            let before_document = answer(&bridge_render(&base, Vec::new())).map(|(document, _)| document);
            let undo = if inverse { match inverse_raster_mutation(&base, &mutation) { Ok(ops) => ops, Err(error) => { Mutation::retire_cold(mutation); retire_bridge_snapshot(base); return Err(error.to_string()); } } } else { Vec::new() };
            let applied = bridge_step(&base, &mutation);
            Mutation::retire_cold(mutation);
            retire_bridge_snapshot(base);
            let (mut current, codes) = match applied { Ok(pair) => pair, Err(error) => { for op in undo { Mutation::retire_cold(op); } return Err(error); } };
            if !codes.is_empty() { retire_bridge_snapshot(current); for op in undo { Mutation::retire_cold(op); } return Err(format!("{kind}: {codes:?}")); }
            let changed = answer(&bridge_render(&current, Vec::new())).map(|(document, _)| document);
            let mut pending = undo.into_iter().rev();
            while let Some(op) = pending.next() {
                let next = bridge_step(&current, &op);
                Mutation::retire_cold(op);
                match next {
                    Ok((next, codes)) if codes.is_empty() => retire_bridge_snapshot(std::mem::replace(&mut current, next)),
                    Ok((next, codes)) => { retire_bridge_snapshot(next); retire_bridge_snapshot(current); for op in pending { Mutation::retire_cold(op); } return Err(format!("{kind} undo: {codes:?}")); },
                    Err(error) => { retire_bridge_snapshot(current); for op in pending { Mutation::retire_cold(op); } return Err(error); }
                }
            }
            let restored = answer(&bridge_render(&current, Vec::new())).map(|(document, _)| document);
            retire_bridge_snapshot(current);
            let before = before_document?; let changed = changed?;
            law::mutation_is_observable(kind, &changed, &before, &[])?;
            let projection = if inverse { let restored = restored?; law::inverse_restores(kind, &restored, &before)?; Json::Object(vec![("mutated".into(), changed), ("restored".into(), restored)]) } else { changed };
            Ok(Outcome::with_raw(projection.to_string().into_bytes(), projection))
        }
    }

    /// 🎯️ Applies one kind to the REAL derived Semio demo board with the parameters the feature
    /// states. The observability law is asserted here in role: every real-document row edits the tree
    /// or the asset pool, so a mutation that quietly did nothing cannot pass by agreeing with an
    /// unchanged document.
    pub fn mutate(kind: &'static str) -> impl Fn(&Context) -> Result<Outcome, String> {
        move |ctx: &Context| {
            let before = fixture_text(ctx, "🔣️.snapshot.json")?;
            let (document, codes) = answer(&apply_raster_mutation_json(&before, ctx.doc_string()?)?)?;
            if !codes.is_empty() {
                return Err(format!("mutate-{kind}: the feature's parameters raised {codes:?}"));
            }
            law::mutation_is_observable(kind, &document, &parse_json(&before)?, &[])?;
            Ok(Outcome::with_raw(document.to_string().into_bytes(), document))
        }
    }

    /// ↩️ Applies one kind to the REAL derived board and then EVERY step of its own computed inverse.
    /// The projection carries BOTH documents: projecting only the restored one would make all
    /// rows project the same value and the differential would be vacuous.
    pub fn inverse(kind: &'static str) -> impl Fn(&Context) -> Result<Outcome, String> {
        move |ctx: &Context| {
            let before = fixture_text(ctx, "🔣️.snapshot.json")?;
            let (mutated, codes) = answer(&apply_raster_mutation_json(&before, ctx.doc_string()?)?)?;
            if !codes.is_empty() {
                return Err(format!("inverse-{kind}: the forward mutation raised {codes:?}"));
            }
            law::mutation_is_observable(kind, &mutated, &parse_json(&before)?, &[])?;
            let (restored, _codes) = answer(&undo_raster_mutation_json(&before, ctx.doc_string()?)?)?;
            law::inverse_restores(kind, &restored, &parse_json(&before)?)?;
            let projection = Json::Object(vec![("mutated".to_string(), mutated), ("restored".to_string(), restored)]);
            Ok(Outcome::with_raw(projection.to_string().into_bytes(), projection))
        }
    }

    /// 📐️ Replays one committed handcrafted specification vector, read through the plan's declared
    /// fixtures — the same three files the Python reference reads. The feature's `verdict` column
    /// states which of the three answers the vector commits to: `applied` must reach the committed
    /// after-document AND move it, `noop` must reach it WITHOUT moving it, and `refused` must leave
    /// the document alone. All three additionally require the diagnostic the leaf's own committed
    /// `🎯️outcome` declares, which is what keeps a declared no-op distinguishable from a mutation
    /// that quietly did nothing.
    pub fn spec_vector(kind: &'static str) -> impl Fn(&Context) -> Result<Outcome, String> {
        move |ctx: &Context| {
            let before = fixture_text(ctx, "⬅️before")?;
            let mutation = fixture_text(ctx, "🦠️mutation")?;
            let after = fixture_text(ctx, "➡️after")?;
            let verdict = ctx.doc_json()?.str("verdict");
            let (document, codes) = if kind == "add-layer-asset" {
                use semio_os_kernel::{Mutation, __value::RetainedCloneGrant};
                use semio_s_artifact_raster_raster_model::{RasterImagePayload, SemioImageSnapshot};
                use semio_s_artifact_raster_raster_mutations::{RasterMutation, text::{bridge_decode_pair, bridge_step, bridge_render, retire_bridge_snapshot}};
                use semio_s_artifact_raster_raster_mutations_pixels::add_layer_asset::AddLayerAsset;
                let request = parse_json(&mutation)?;
                let image = request.get("asset").ok_or_else(|| "asset payload missing".to_string())?;
                let image: SemioImageSnapshot = semio_framework_pack_json::from_json_str(&image.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())?;
                let grant = RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 128 };
                let payload = RasterImagePayload::from_owned(image, grant).result.map_err(|(error, _)| error.to_string())?.0;
                let forward = RasterMutation::AddLayerAsset(AddLayerAsset { asset_id: request.str("assetId"), asset: payload });
                let (base, dummy) = match bridge_decode_pair(&before, r#"{"mutation":"changeLayerVisible","layerId":"brighten","newVisible":true}"#) {
                    Ok(pair) => pair, Err(error) => { Mutation::retire_cold(forward); return Err(error); }
                };
                Mutation::retire_cold(dummy);
                let applied = bridge_step(&base, &forward);
                Mutation::retire_cold(forward);
                retire_bridge_snapshot(base);
                let (document, codes) = applied?;
                let result = answer(&bridge_render(&document, codes));
                retire_bridge_snapshot(document);
                result?
            } else { answer(&apply_raster_mutation_json(&before, &mutation)?)? };
            let expected = parse_json(&after)?;
            if let Some(first) = law::divergence(&document, &expected) {
                return Err(format!("spec-vector-{kind}: the applied document does not match the committed after-document — {first}"));
            }
            raised(kind, &codes)?;
            match verdict.as_str() {
                "applied" => {
                    law::mutation_is_observable(kind, &document, &parse_json(&before)?, &[])?;
                    let (restored, _codes) = answer(&undo_raster_mutation_json(&before, &mutation)?)?;
                    law::inverse_restores(kind, &restored, &parse_json(&before)?)?;
                }
                "noop" | "refused" => {
                    if let Some(first) = law::divergence(&document, &parse_json(&before)?) {
                        return Err(format!("spec-vector-{kind}: the committed vector declares a {verdict}, but the document moved — {first}"));
                    }
                }
                other => return Err(format!("spec-vector-{kind}: the feature declares an unknown verdict {other:?}")),
            }
            Ok(Outcome::with_raw(document.to_string().into_bytes(), document))
        }
    }

    /// 🔁️ Two identities in one scenario, because they can only be asserted in two different places.
    ///
    /// The CARRIER identity is Rust-only and asserted here in role, on the artifact's own committed
    /// example: the reparsed document must agree with the first parse, and the reprinted text must
    /// reproduce the committed bytes. The byte half is `carrier_is_exact` rather than the wave's
    /// usual no-pass-through tripwire because the committed `🗣️.dsl.semio` is this codec's OWN
    /// canonical output, committed as the artifact's example.
    ///
    /// The DOCUMENT identity is what the Python reference can also produce: the document this
    /// subset's own JSON codec reads out of the derived real board. The feature's doc string carries
    /// a `changeLayerVisible` payload naming the value the board ALREADY holds, which is the only way
    /// to reach the bridge's decode without applying an edit.
    pub fn round_trip(ctx: &Context) -> Result<Outcome, String> {
        let input = ctx.input_bytes(&uri_in(ctx, "🎬️demo/🗣️.dsl.semio")?)?;
        let text = String::from_utf8(input.clone()).map_err(|error| format!("identity-round-trip: the committed example is not UTF-8: {error}"))?;
        let value = parse_json(&round_trip_raster_dsl(&text)?)?;
        let parsed = value.get("snapshot").cloned().ok_or_else(|| "the bridge answer carries no snapshot".to_string())?;
        let reparsed = value.get("reparsed").cloned().ok_or_else(|| "the bridge answer carries no reparsed document".to_string())?;
        law::round_trip_preserves(&reparsed, &parsed)?;
        law::carrier_is_exact(value.str("printed").as_bytes(), &input)?;
        let derived = fixture_text(ctx, "🔣️.snapshot.json")?;
        let (document, codes) = answer(&apply_raster_mutation_json(&derived, ctx.doc_string()?)?)?;
        if let Some(first) = law::divergence(&document, &parse_json(&derived)?) {
            return Err(format!("identity-round-trip: the doc string must name the value the derived board already holds, but applying it moved the document — {first}"));
        }
        if !codes.is_empty() && super::declared_code("add-layer-asset") != Some(codes[0].as_str()) {
            return Err(format!("identity-round-trip: reading the derived board raised {codes:?}"));
        }
        Ok(Outcome::with_raw(document.to_string().into_bytes(), document))
    }

    /// 🎯️ Constructs the authored selection through the real paid packed-coverage builder.
    fn selection_pair(blank: &str, payload: &str) -> Result<(semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot, semio_s_artifact_raster_raster_mutations::RasterMutation), String> {
        use semio_framework_pixels::{BlockingTurns, EffectTurns};
        use semio_os_kernel::__value::{OriginalRetirementFailure, RetainedAllocationEffect, RetainedCloneGrant, retained_clone::OriginalEffectReply};
        use semio_s_artifact_raster_raster_model::{RasterSelectionSpan, RasterSelectionSpansBuilder};
        use semio_s_artifact_raster_raster_mutations::{RasterMutation, text::bridge_decode_pair};
        let mut request = parse_json(payload)?;
        let rows = match &mut request {
            Json::Object(fields) => {
                let (_, selection) = fields.iter_mut().find(|(key, _)| key == "selection").ok_or_else(|| "selection missing".to_string())?;
                let rows = semio_framework_pack_json::from_json_str::<Vec<RasterSelectionSpan>>(&selection.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())?;
                *selection = Json::Null;
                rows
            }
            _ => return Err("mutation is not an object".into()),
        };
        let (snapshot, mut mutation) = bridge_decode_pair(blank, &request.to_string())?;
        let mut turns = BlockingTurns::new(1 << 20);
        let mut builder = RasterSelectionSpansBuilder::new(rows.len()).expect("selection fixture admitted");
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 16, maximum_capacity_bytes: 1 << 13, maximum_release_bytes: 1 << 13, maximum_depth: 128 };
        let expected = rows.len();
        let (mut rows, mut row, mut accepted) = (rows.into_iter(), None, 0usize);
        let selection = loop {
            if builder.output_ready() {
                break turns.turn(grant, |effect| builder.take(effect)).expect("selection take").expect("selection funded");
            }
            if builder.accepts_row() {
                row = row.or_else(|| rows.next());
                turns.turn(grant, |effect| builder.push(&mut row, effect)).expect("selection push");
                accepted += usize::from(row.is_none());
            } else if accepted == expected && !builder.finishing() {
                turns.turn(grant, |effect| builder.finish(effect)).expect("selection finish");
            } else {
                turns.turn(grant, |effect| builder.advance(effect)).expect("selection advance");
            }
        };
        while !builder.terminal_is_empty() {
            turns.turn(grant, |effect: &mut RetainedAllocationEffect<'_>| -> Result<(), OriginalRetirementFailure> {
                if !builder.is_closing() { return builder.begin_close_paid(effect).map(drop).map_err(OriginalRetirementFailure::from); }
                let mut slot = None;
                let reply = OriginalEffectReply::borrow(&mut slot).map_err(OriginalRetirementFailure::from)?;
                builder.close_into(grant.maximum_copy_bytes, effect, reply).map_err(OriginalRetirementFailure::from)?;
                slot.take().map_or(Ok(()), |settled| settled.map(drop))
            }).expect("selection builder closes");
        }
        let selection = selection.ok_or("funded selection builder returned no output")?;
        match &mut mutation { RasterMutation::FillSelection(fill) => fill.selection = Some(selection), _ => unreachable!("fixture is fill selection") }
        Ok((snapshot, mutation))
    }

    /// 🔲 Applies a pixel operation to an owned image and projects its samples before and after undo.
    pub fn pixel(kind: &'static str, inverse: bool) -> impl Fn(&Context) -> Result<Outcome, String> {
        move |ctx| {
            use semio_os_kernel::Mutation;
            use semio_s_artifact_raster_raster_model::{flatten_raster_layers, raster_image, RasterLayerNode};
            use semio_s_artifact_raster_raster_mutations::{inverse_raster_mutation, text::{bridge_decode_pair, bridge_step, bridge_render, retire_bridge_snapshot}};
            let blank = fixture_text(ctx, "⬅️before")?;
            let seed = r#"{"mutation":"writePixelRegion","layerId":"paint","target":"pixels","x":0,"y":0,"width":1,"height":1,"samples":"/wAA/w==","runs":""}"#;
            let (empty, seed) = bridge_decode_pair(&blank, seed)?;
            let seeded = bridge_step(&empty, &seed);
            Mutation::retire_cold(seed);
            retire_bridge_snapshot(empty);
            let (base, codes) = seeded?;
            if !codes.is_empty() { retire_bridge_snapshot(base); return Err(format!("seed: {codes:?}")); }
            let payload = match ctx.doc_string() { Ok(value) => value, Err(error) => { retire_bridge_snapshot(base); return Err(error); } };
            let decoded = if kind == "fill-selection" { selection_pair(&blank, payload) } else { bridge_decode_pair(&blank, payload) };
            let (unused, mutation) = match decoded { Ok(value) => value, Err(error) => { retire_bridge_snapshot(base); return Err(error); } };
            retire_bridge_snapshot(unused);
            let result = (|| {
                let pixels = |snapshot: &semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot| -> Result<Json, String> {
                    let key = flatten_raster_layers(&snapshot.layers).into_iter().find_map(|node| match node { RasterLayerNode::Pixel { id, image_key: Some(key), .. } if id == "paint" => Some(key.clone()), _ => None }).ok_or_else(|| "missing image binding".to_string())?;
                    let image = raster_image(&snapshot.assets, &key).ok_or_else(|| "missing owned image".to_string())?;
                    parse_json(&format!("{{\"width\":{},\"height\":{},\"samples\":{:?}}}", image.width, image.height, image.frames[0].rgba8))
                };
                let before = pixels(&base)?;
                let before_document = answer(&bridge_render(&base, Vec::new())).map(|(document, _)| document)?;
                let undo = inverse_raster_mutation(&base, &mutation).map_err(|e| format!("inverse: {e:?}"))?;
                let applied = bridge_step(&base, &mutation);
                let (mut current, codes) = match applied { Ok(value) => value, Err(error) => { for op in undo { Mutation::retire_cold(op); } return Err(error); } };
                if !codes.is_empty() { for op in undo { Mutation::retire_cold(op); } retire_bridge_snapshot(current); return Err(format!("{kind}: {codes:?}")); }
                let changed = pixels(&current);
                let mut pending = undo.into_iter().rev();
                while let Some(op) = pending.next() {
                    let next = bridge_step(&current, &op);
                    Mutation::retire_cold(op);
                    match next { Ok((snapshot, codes)) if codes.is_empty() => retire_bridge_snapshot(std::mem::replace(&mut current, snapshot)), Ok((snapshot, codes)) => { retire_bridge_snapshot(snapshot); retire_bridge_snapshot(current); for op in pending { Mutation::retire_cold(op); } return Err(format!("{kind} undo: {codes:?}")); }, Err(error) => { retire_bridge_snapshot(current); for op in pending { Mutation::retire_cold(op); } return Err(error); } }
                }
                let restored = pixels(&current);
                let restored_document = answer(&bridge_render(&current, Vec::new())).map(|(document, _)| document);
                retire_bridge_snapshot(current);
                law::inverse_restores(kind, &restored_document?, &before_document)?;
                let changed = changed?;
                let restored = restored?;
                law::mutation_is_observable(kind, &changed, &before, &[])?;
                law::inverse_restores(kind, &restored, &before)?;
                let projection = if inverse { Json::Object(vec![("mutated".into(), changed), ("restored".into(), restored)]) } else { changed };
                Ok(Outcome::with_raw(projection.to_string().into_bytes(), projection))
            })();
            Mutation::retire_cold(mutation);
            retire_bridge_snapshot(base);
            result
        }
    }
    //#endregion 🔖️Handlers
}
//#endregion 🔖️Subject

//#region 🔖️Registration
/// 🧭️ Registration entry point the generated host calls, by FULL expanded scenario id. SUBJECT only:
/// the reference for every scenario here is the Python implementation beside this file, and
/// registering an oracle handler as well would put this repository's answer on both sides.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    {
        let mut built = built;
        for kind in KINDS {
            if matches!(*kind, "add-layer-asset" | "remove-layer-asset") {
                built = built.subject(&format!("mutate-{kind}"), subject::asset(kind, false));
                built = built.subject(&format!("inverse-{kind}"), subject::asset(kind, true));
            } else {
                built = built.subject(&format!("mutate-{kind}"), subject::mutate(kind));
                built = built.subject(&format!("inverse-{kind}"), subject::inverse(kind));
            }
            if !matches!(*kind, "change-layer-locked" | "change-layer-adjustment-parameter" | "change-layer-mask" | "change-layer-transform" | "change-layer-alpha-locked") {
                built = built.subject(&format!("spec-vector-{kind}"), subject::spec_vector(kind));
            }
        }
        for kind in ["paint-stroke", "fill-region", "apply-filter", "transform-image", "fill-selection", "write-pixel-region", "erase-similar"] {
            built = built.subject(&format!("mutate-{kind}"), subject::pixel(kind, false));
            built = built.subject(&format!("inverse-{kind}"), subject::pixel(kind, true));
        }
        return built.subject("identity-round-trip", subject::round_trip);
    }
    #[cfg(not(feature = "sut"))]
    {
        let _ = (KINDS, UNOBSERVABLE);
        built
    }
}
//#endregion 🔖️Registration
