//! 🦀️ Semio IMAGE exhaustive mutation case — Rust SUBJECT adapter. Ticket 26/08/23/END-TO-END-
//! TESTING-REFACTOR.
//!
//! **This file no longer serves the oracle role.** The reference for `semio-v1-image-mutate` is the
//! registered oracle `semio-image-python-pillow-independent` (`../../🏅️standards/🔖️v1/🪆️subsets/
//! 🖼️image/🔣️oracle.json`) — Pillow for the raster payload it genuinely speaks, plus an
//! independent Python implementation of the semio-native carrier and the thirteen verbs, living
//! beside this file as `🐍️component.py`. The runner dispatches the oracle role there and the subject
//! role here, and compares the two projections under `@comparison-ordered-json-v1`. Registering
//! oracle handlers here as well would put this repository's own answer on both sides of that
//! comparison, which is the precise failure the platform exists to prevent.
//!
//! **Where Pillow bites.** Every scenario that produces frames projects a `raster` report beside the
//! document: per frame, whether the plane length matches `width * height * 4`, and — when it does —
//! the reconstructed image's mode, size, per-band extrema and distinct-colour count. The oracle side
//! obtains those four facts by handing the planes to Pillow; this side computes them here, by hand,
//! from the same planes. A projection therefore matches only when a raster library that has never
//! seen this repository and this repository's own codec agree about the actual samples.
//!
//! **What the handlers assert in role.** Parity across the two implementations is the primary
//! evidence, but each side still states its own law so a scenario can fail for the right reason with
//! a readable message: `inverse-<kind>` requires the mutation's OWN computed inverse to restore the
//! artifact, `spec-vector-<kind>` requires the applied snapshot to be the committed after-snapshot,
//! and `identity-round-trip` requires both committed encodings to be reproduced byte for byte
//! through `law::carrier_is_exact`.
//!
//! **How the fixture reaches typed values.** The generated test host links only
//! `semio-repo-test-host` and, behind `sut`, this subset's own crate — no `serde`, no `serde_json`,
//! and this crate's `protocol`/`store` extern-crate aliases are private (`🦀️.rs`), so neither
//! `protocol::Mutation` nor a `serde` derive is nameable from here. The small forward-only decoder
//! below therefore reads JSON STRUCTURE field by field, mirroring each payload's own declared serde
//! shape; it never invents or reimplements any mutation SEMANTICS, which still run through the real
//! entry points. Every input is read from a fixture the FEATURE declares, so neither adapter holds a
//! transcription that could drift away from what the other one read.

use semio_repo_test_host::Adapter;


//#region 🔖️Subject
#[cfg(feature = "sut")]
mod subject {
    use semio_repo_test_host::{digest, Context, Json, Outcome};
    use semio_os_kernel::apply_diff_cold;
    use semio_repo_test_host::law::carrier_is_exact;
    use semio_s_artifact_stdio_semio_base::schema::mutations::outcome::semio_mutation_refusals;
    use semio_s_artifact_stdio_semio_image::schema::mutations::{diff_semio_image_mutation, insert_frame, inverse_semio_image_mutation, move_frame, remove_frame, remove_metadata_entry, set_bit_depth, set_colorspace, set_dimensions, set_frame_delay, set_frame_pixels, set_icc, set_metadata_entry, SemioImageMutation};
    use semio_s_artifact_stdio_semio_image::schema::snapshot::{SemioColorspace, SemioImageFrame, SemioImageMetadataEntry, SemioImageSnapshot};
    use semio_s_artifact_stdio_semio_image::io::binary::snapshot::encode_semio_image_pack;
    use semio_s_artifact_stdio_semio_image::io::binary::snapshot::decode_semio_image_pack;
    use semio_s_artifact_stdio_semio_image::io::text::snapshot::print_semio_image_dsl;
    use semio_s_artifact_stdio_semio_image::io::text::snapshot::parse_semio_image_dsl;
    use std::collections::BTreeSet;

    //#region 🔖️Input
    /// 🎞️ The real derived animation — the first three native-resolution frames of the committed
    /// `🖼️color-animated-text.gif`, decoded by Pillow once and committed here with its provenance.
    const ARTIFACT_DSL: &str = "shared://🖼️mutate-semio-image/🗣️.dsl.semio";
    /// 🎒️ The same animation in its binary envelope, written by a separate codec from the DSL text.
    const ARTIFACT_PACK: &str = "shared://🖼️mutate-semio-image/🎒️.pack.semio";

    /// 🧫️ Every fixture URI of one scheme the scenario's steps name, in step order. The feature is
    /// the single place those paths are written down; both adapters read them from there.
    fn step_uris(ctx: &Context, prefix: &str) -> Vec<String> {
        ctx.step_input_uris().into_iter().filter(|uri| uri.starts_with(prefix)).collect()
    }

    fn mutation_uri(ctx: &Context) -> Option<String> {
        step_uris(ctx, "shared://🖼️mutate-semio-image/").into_iter().find(|uri| uri.ends_with("/🦠️mutation/🔣️.json"))
    }
    //#endregion 🔖️Input

    //#region 🔖️Decode
    fn u32_field(json: &Json, key: &str) -> Result<u32, String> {
        match json.get(key) {
            Some(Json::Number(value)) => Ok(*value as u32),
            other => Err(format!("expected a numeric field {key:?}, found {other:?}")),
        }
    }
    fn usize_field(json: &Json, key: &str) -> Result<usize, String> {
        u32_field(json, key).map(|value| value as usize)
    }
    const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    fn encode_octets(bytes: &[u8]) -> String {
        let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
        for part in bytes.chunks(3) {
            let word = (u32::from(part[0]) << 16) | (u32::from(*part.get(1).unwrap_or(&0)) << 8) | u32::from(*part.get(2).unwrap_or(&0));
            for position in 0..4 {
                text.push(if position <= part.len() { BASE64[((word >> (18 - 6 * position)) & 63) as usize] as char } else { '=' });
            }
        }
        text
    }
    fn decode_octets(text: &str) -> Result<Vec<u8>, String> {
        let bytes = text.as_bytes();
        if bytes.len() % 4 != 0 { return Err("base64 octets need a multiple of four characters".to_string()); }
        let mut octets = Vec::with_capacity(bytes.len() / 4 * 3);
        for (group, quad) in bytes.chunks(4).enumerate() {
            let last = (group + 1) * 4 == bytes.len();
            let padding = quad.iter().rev().take_while(|byte| **byte == b'=').count();
            if padding > 2 || padding > 0 && !last { return Err("base64 octets carry misplaced padding".to_string()); }
            let mut word = 0u32;
            for (position, byte) in quad[..4 - padding].iter().enumerate() {
                let sextet = BASE64.iter().position(|candidate| candidate == byte).ok_or_else(|| format!("{:?} is not a base64 character", *byte as char))? as u32;
                word |= sextet << (18 - 6 * position);
            }
            let produced = 3 - padding;
            if word & ((1u32 << (8 * (3 - produced))) - 1) != 0 { return Err("base64 octets carry non-canonical trailing bits".to_string()); }
            octets.extend_from_slice(&word.to_be_bytes()[1..1 + produced]);
        }
        Ok(octets)
    }
    fn bytes_field(json: &Json, key: &str) -> Result<Vec<u8>, String> {
        match json.get(key) {
            Some(Json::String(text)) => decode_octets(text).map_err(|error| format!("expected base64 octets in {key:?}: {error}")),
            other => Err(format!("expected base64 octets in {key:?}, found {other:?}")),
        }
    }
    fn optional_bytes_field(json: &Json, key: &str) -> Result<Option<Vec<u8>>, String> {
        match json.get(key) {
            Some(Json::String(_)) => bytes_field(json, key).map(Some),
            _ => Ok(None),
        }
    }
    fn decode_colorspace(tag: &str) -> Result<SemioColorspace, String> {
        match tag {
            "rgb" => Ok(SemioColorspace::Rgb),
            "rgba" => Ok(SemioColorspace::Rgba),
            "grayscale" => Ok(SemioColorspace::Grayscale),
            "grayscaleAlpha" => Ok(SemioColorspace::GrayscaleAlpha),
            "indexed" => Ok(SemioColorspace::Indexed),
            other => Err(format!("unknown colorspace tag {other:?}")),
        }
    }
    fn decode_frame(json: &Json) -> Result<SemioImageFrame, String> {
        Ok(SemioImageFrame { delay_ms: u32_field(json, "delayMs")?, rgba8: bytes_field(json, "rgba8")? })
    }
    fn decode_snapshot(json: &Json) -> Result<SemioImageSnapshot, String> {
        Ok(SemioImageSnapshot {
            schema: json.str("schema"),
            width: u32_field(json, "width")?,
            height: u32_field(json, "height")?,
            colorspace: decode_colorspace(&json.str("colorspace"))?,
            bit_depth: u32_field(json, "bitDepth")? as u8,
            frames: json.array("frames").iter().map(decode_frame).collect::<Result<Vec<_>, _>>()?,
            icc: optional_bytes_field(json, "icc")?,
            metadata: json.array("metadata").iter().map(|entry| SemioImageMetadataEntry { key: entry.str("key"), value: entry.str("value") }).collect(),
        })
    }
    fn decode_mutation(json: &Json, base: &SemioImageSnapshot) -> Result<SemioImageMutation, String> {
        match json.str("mutation").as_str() {
            "setDimensions" => Ok(SemioImageMutation::SetDimensions(set_dimensions::SetDimensions { width: u32_field(json, "width")?, height: u32_field(json, "height")? })),
            "setColorspace" => Ok(SemioImageMutation::SetColorspace(set_colorspace::SetColorspace { colorspace: decode_colorspace(&json.str("colorspace"))? })),
            "setBitDepth" => Ok(SemioImageMutation::SetBitDepth(set_bit_depth::SetBitDepth { bit_depth: u32_field(json, "bit_depth")? as u8 })),
            "setIcc" => Ok(SemioImageMutation::SetIcc(set_icc::SetIcc { icc: optional_bytes_field(json, "icc")? })),
            "insertFrame" => Ok(SemioImageMutation::InsertFrame(insert_frame::InsertFrame { index: usize_field(json, "index")?, frame: decode_frame(json.get("frame").ok_or("insertFrame payload carries no frame")?)? })),
            "removeFrame" => Ok(SemioImageMutation::RemoveFrame(remove_frame::RemoveFrame { index: usize_field(json, "index")? })),
            "moveFrame" => Ok(SemioImageMutation::MoveFrame(move_frame::MoveFrame { from: usize_field(json, "from")?, to: usize_field(json, "to")? })),
            "setFrameDelay" => Ok(SemioImageMutation::SetFrameDelay(set_frame_delay::SetFrameDelay { index: usize_field(json, "index")?, delay_ms: u32_field(json, "delay_ms")? })),
            "setFramePixels" => Ok(SemioImageMutation::SetFramePixels(set_frame_pixels::SetFramePixels { index: usize_field(json, "index")?, rgba8: bytes_field(json, "rgba8")? })),
            "setMetadataEntry" => Ok(SemioImageMutation::SetMetadataEntry(set_metadata_entry::SetMetadataEntry { key: json.str("key"), value: json.str("value"), at: None })),
            "removeMetadataEntry" => Ok(SemioImageMutation::RemoveMetadataEntry(remove_metadata_entry::RemoveMetadataEntry { key: json.str("key") })),
            other => Err(format!("no decoder for mutation variant {other:?}")),
        }
    }

    /// 🎞️ The real derived animation, parsed through this repository's own DSL codec.
    fn artifact(ctx: &Context) -> Result<SemioImageSnapshot, String> {
        let text = String::from_utf8(ctx.input_bytes(ARTIFACT_DSL)?).map_err(|error| format!("the derived artifact is not UTF-8: {error}"))?;
        parse_semio_image_dsl(&text)
    }

    fn payload(ctx: &Context, base: &SemioImageSnapshot) -> Result<SemioImageMutation, String> {
        let json = match mutation_uri(ctx) {
            Some(uri) => ctx.input_json(&uri)?,
            None => ctx.doc_json()?,
        };
        decode_mutation(&json, base).map_err(|error| format!("{}: {error}", ctx.scenario.id))
    }
    //#endregion 🔖️Decode

    //#region 🔖️Projection
    fn colorspace_tag(colorspace: SemioColorspace) -> &'static str {
        match colorspace {
            SemioColorspace::Rgb => "rgb",
            SemioColorspace::Rgba => "rgba",
            SemioColorspace::Grayscale => "grayscale",
            SemioColorspace::GrayscaleAlpha => "grayscaleAlpha",
            SemioColorspace::Indexed => "indexed",
        }
    }
    fn bytes_json(bytes: &[u8]) -> Json {
        Json::String(encode_octets(bytes))
    }
    fn number(value: usize) -> Json {
        Json::Number(value as f64)
    }
    /// 🎯️ The projection every scenario compares under `ordered-json-v1`: the snapshot's own
    /// structural JSON shape, with every RGBA8 sample present rather than summarised.
    fn snapshot_json(snapshot: &SemioImageSnapshot) -> Json {
        Json::Object(vec![
            ("schema".to_string(), Json::String(snapshot.schema.clone())),
            ("width".to_string(), Json::Number(snapshot.width as f64)),
            ("height".to_string(), Json::Number(snapshot.height as f64)),
            ("colorspace".to_string(), Json::String(colorspace_tag(snapshot.colorspace).to_string())),
            ("bitDepth".to_string(), Json::Number(snapshot.bit_depth as f64)),
            ("frames".to_string(), Json::Array(snapshot.frames.iter().map(|frame| Json::Object(vec![("delayMs".to_string(), Json::Number(frame.delay_ms as f64)), ("rgba8".to_string(), bytes_json(&frame.rgba8))])).collect())),
            ("icc".to_string(), snapshot.icc.as_ref().map(|bytes| bytes_json(bytes)).unwrap_or(Json::Null)),
            ("metadata".to_string(), Json::Array(snapshot.metadata.iter().map(|entry| Json::Object(vec![("key".to_string(), Json::String(entry.key.clone())), ("value".to_string(), Json::String(entry.value.clone()))])).collect())),
        ])
    }

    /// 🖼️ The four facts the oracle obtains from Pillow, computed here by hand from the same planes:
    /// whether an `RGBA` image of the declared geometry can be reconstructed from the plane at all,
    /// and — when it can — its mode, its size, its per-band extrema and its distinct-colour count.
    /// The band order is the interleave order the model declares, red first and alpha last.
    fn raster_json(snapshot: &SemioImageSnapshot) -> Json {
        let declared = snapshot.width as usize * snapshot.height as usize * 4;
        let frames = snapshot
            .frames
            .iter()
            .enumerate()
            .map(|(index, frame)| {
                let mut fields = vec![("index".to_string(), number(index)), ("planeBytes".to_string(), number(frame.rgba8.len())), ("declaredBytes".to_string(), number(declared))];
                if declared == 0 || frame.rgba8.len() != declared {
                    fields.push(("reconstructable".to_string(), Json::Bool(false)));
                    return Json::Object(fields);
                }
                fields.push(("reconstructable".to_string(), Json::Bool(true)));
                fields.push(("mode".to_string(), Json::String("RGBA".to_string())));
                fields.push(("size".to_string(), Json::Array(vec![Json::Number(snapshot.width as f64), Json::Number(snapshot.height as f64)])));
                let extrema = (0..4)
                    .map(|band| {
                        let samples = frame.rgba8.iter().skip(band).step_by(4);
                        let (low, high) = samples.fold((u8::MAX, u8::MIN), |(low, high), sample| (low.min(*sample), high.max(*sample)));
                        Json::Array(vec![Json::Number(low as f64), Json::Number(high as f64)])
                    })
                    .collect();
                fields.push(("extrema".to_string(), Json::Array(extrema)));
                let colours: BTreeSet<[u8; 4]> = frame.rgba8.chunks_exact(4).map(|pixel| [pixel[0], pixel[1], pixel[2], pixel[3]]).collect();
                fields.push(("colours".to_string(), number(colours.len())));
                Json::Object(fields)
            })
            .collect();
        Json::Object(vec![("library".to_string(), Json::String("pillow".to_string())), ("frames".to_string(), Json::Array(frames))])
    }

    /// 🚨️ A failure message that names WHAT disagreed, in the same structural JSON both sides
    /// project — trimmed, because a real animation's planes are hundreds of kilobytes.
    fn disagreement(what: &str, got: &SemioImageSnapshot, expected: &SemioImageSnapshot) -> String {
        let short = |snapshot: &SemioImageSnapshot| {
            let frames = snapshot.frames.iter().map(|frame| format!("{{delayMs:{},planeBytes:{},planeDigest:{}}}", frame.delay_ms, frame.rgba8.len(), digest(&frame.rgba8))).collect::<Vec<_>>().join(",");
            let metadata = snapshot.metadata.iter().map(|entry| format!("{}={}", entry.key, entry.value)).collect::<Vec<_>>().join(",");
            format!("{}x{} {} bitDepth={} icc={} frames=[{}] metadata=[{}]", snapshot.width, snapshot.height, colorspace_tag(snapshot.colorspace), snapshot.bit_depth, snapshot.icc.as_ref().map(|bytes| bytes.len().to_string()).unwrap_or_else(|| "none".to_string()), frames, metadata)
        };
        format!("{what}\n     got: {}\nexpected: {}", short(got), short(expected))
    }

    fn apply(current: &mut SemioImageSnapshot, step: &SemioImageMutation, what: &str) -> Result<(), String> {
        let outcome = diff_semio_image_mutation(step, current);
        let refusals = semio_mutation_refusals(&outcome);
        if refusals.is_empty() {
            *current = apply_diff_cold(outcome.diff(), current).map_err(|error| format!("the diff could not be applied: {error:?}"))?;
            return Ok(());
        }
        Err(format!("{what}: the mutation was rejected: {refusals:?}"))
    }
    //#endregion 🔖️Projection

    //#region 🔖️Handlers
    /// 🎯️ One verb applied to the real derived animation by this repository's codec alone.
    pub fn mutate(ctx: &Context) -> Result<Outcome, String> {
        let mut current = artifact(ctx)?;
        let step = payload(ctx, &current)?;
        apply(&mut current, &step, &ctx.scenario.id)?;
        Ok(Outcome::projection(Json::Object(vec![("document".to_string(), snapshot_json(&current)), ("raster".to_string(), raster_json(&current))])))
    }

    /// ↩️ The metamorphic inverse law on the real animation: applying the verb and then its OWN
    /// computed inverse must restore it exactly — frame order, every sample and the ICC blob
    /// included.
    pub fn inverse(ctx: &Context) -> Result<Outcome, String> {
        let base = artifact(ctx)?;
        let step = payload(ctx, &base)?;
        let mut current = base.clone();
        apply(&mut current, &step, &ctx.scenario.id)?;
        let mutated = snapshot_json(&current);
        for undo in inverse_semio_image_mutation(&step, &base).expect("valid retained mutation inverse fixture").into_iter().rev() {
            apply(&mut current, &undo, &ctx.scenario.id)?;
        }
        if current != base {
            return Err(disagreement(&format!("{}: undoing the mutation did not restore the animation", ctx.scenario.id), &current, &base));
        }
        Ok(Outcome::projection(Json::Object(vec![("mutated".to_string(), mutated), ("restored".to_string(), snapshot_json(&current))])))
    }

    /// 🧫️ The same verb on its committed handcrafted `(before, mutation, after)` vector — a THIRD
    /// statement of what the verb means, independent of both implementations. The nullary kind owns
    /// no leaf, so its payload comes from the scenario's doc string and its expected answer is the
    /// before-snapshot itself.
    pub fn spec_vector(ctx: &Context) -> Result<Outcome, String> {
        let uris = ctx.step_input_uris();
        let before = decode_snapshot(&ctx.input_json(uris.first().ok_or("the scenario names no before-snapshot")?)?)?;
        let (step, expected) = match uris.len() {
            3 => (decode_mutation(&ctx.input_json(&uris[1])?, &before)?, decode_snapshot(&ctx.input_json(&uris[2])?)?),
            _ => (decode_mutation(&ctx.doc_json()?, &before)?, before.clone()),
        };
        let mut current = before;
        apply(&mut current, &step, &ctx.scenario.id)?;
        if current != expected {
            return Err(disagreement(&format!("{}: the applied snapshot does not match the committed after-snapshot", ctx.scenario.id), &current, &expected));
        }
        Ok(Outcome::projection(snapshot_json(&current)))
    }

    /// 🔁️ Both committed encodings of the real derived animation, each re-emitted from the parsed
    /// document.
    ///
    /// 🔒️ **The byte half of the identity law — asserted, and asserted as `carrier_is_exact`.**
    /// `.dsl.semio` is a fixed-layout record grammar and `.pack.semio` is its binary twin; the two
    /// committed artifacts this scenario reads were produced by the INDEPENDENT Python
    /// implementation from the same grammar, so reproducing them BYTE FOR BYTE is the correct answer
    /// here and `law::reparsed_not_copied` would be exactly backwards — the same reading
    /// `🌳️mutate-dag-1` records for `.dag.dsl.semio`. Nor is it a self-comparison: the bytes this side
    /// must match were written by the other implementation, and the digests of what each side
    /// emitted are what the runner compares.
    pub fn identity_round_trip(ctx: &Context) -> Result<Outcome, String> {
        let dsl_bytes = ctx.input_bytes(ARTIFACT_DSL)?;
        let text = String::from_utf8(dsl_bytes.clone()).map_err(|error| format!("identity-round-trip: the derived artifact is not UTF-8: {error}"))?;
        let parsed = parse_semio_image_dsl(&text)?;
        let printed = print_semio_image_dsl(&parsed);
        carrier_is_exact(printed.as_bytes(), &dsl_bytes)?;
        let reparsed = parse_semio_image_dsl(&printed)?;
        if reparsed != parsed {
            return Err(disagreement("identity-round-trip: printing the snapshot back to DSL and reparsing it lost content", &reparsed, &parsed));
        }
        let pack_bytes = ctx.input_bytes(ARTIFACT_PACK)?;
        let unpacked = decode_semio_image_pack(&pack_bytes)?;
        if unpacked != parsed {
            return Err(disagreement("identity-round-trip: the committed binary twin decodes to a different animation than the committed text artifact", &unpacked, &parsed));
        }
        let repacked_bytes = encode_semio_image_pack(&parsed);
        carrier_is_exact(&repacked_bytes, &pack_bytes)?;
        let repacked = decode_semio_image_pack(&repacked_bytes)?;
        if repacked != parsed {
            return Err(disagreement("identity-round-trip: encoding the snapshot to a pack and decoding it back lost content", &repacked, &parsed));
        }
        Ok(Outcome::projection(Json::Object(vec![
            ("document".to_string(), snapshot_json(&parsed)),
            ("raster".to_string(), raster_json(&parsed)),
            ("dslDigest".to_string(), Json::String(digest(printed.as_bytes()))),
            ("packDigest".to_string(), Json::String(digest(&repacked_bytes))),
            ("dslLength".to_string(), number(printed.len())),
            ("packLength".to_string(), number(repacked_bytes.len())),
        ])))
    }
    //#endregion 🔖️Handlers
}
//#endregion 🔖️Subject

//#region 🔖️Registration
/// 🧭️ Registration entry point the generated host calls. Handlers are registered under the Scenario Outline
/// base ids, which the host resolves for every Examples row, and plain scenarios under their own ids. Only
/// subject handlers are registered: the oracle role belongs to `🐍️component.py`.
pub fn adapter() -> Adapter {
    #[allow(unused_mut)]
    let mut built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    {
        built = built
            .subject("mutate", subject::mutate)
            .subject("inverse", subject::inverse)
            .subject("spec-vector", subject::spec_vector);
        built = built.subject("identity-round-trip", subject::identity_round_trip);
    }
    built
}
//#endregion 🔖️Registration
