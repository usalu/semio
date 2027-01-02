import assert from "node:assert/strict";
import { mkdirSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import Parser from "web-tree-sitter";

const ticket = import.meta.dirname;
const generated = join(ticket, "🗑️generated");
const parent = join(generated, "schedule-outline-product");
const target = join(generated, "outline-document-authority");
const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");
const review = readFileSync(join(parent, "review.json"));
assert.equal(sha(review), "02325be3bdd09695fa2f65878aa6bf7fb6a4d969d34f84c8a56c710891dad749");
const source = JSON.parse(review.toString()).changes as { path: string; after: string; stage: string }[];

function replaceExact(value: string, before: string, after: string) {
    const index = value.indexOf(before);
    assert.ok(index >= 0 && value.indexOf(before, index + before.length) === -1, "Missing or ambiguous source preimage");
    return value.slice(0, index) + after + value.slice(index + before.length);
}

const functions = `
/// 🧷️ Binds a typed Outline action to the original document and window presentation.
pub fn outline_presentation_anchor(surface: &str, view: &str, revision: [u8; 32], generation: u64, window_epoch: &str) -> String {
    format!("{}@{generation:016x}.{window_epoch}", outline_anchor(surface, view, Some(revision)))
}

/// 🛡️ Checks the original surface, complete revision and generations without rebuilding the outline.
pub fn outline_presentation_is_current(anchor: &str, surface: &str, revision: [u8; 32], generation: u64, window_epoch: &str) -> bool {
    let Some((address, frontier)) = anchor.rsplit_once('@') else { return false };
    let Some((captured_generation, captured_epoch)) = frontier.split_once('.') else { return false };
    let Some((address, captured_revision)) = address.rsplit_once(':') else { return false };
    let Some((captured_surface, _)) = address.split_once(':') else { return false };
    captured_surface == surface
        && captured_epoch == window_epoch
        && exact_outline_hex(captured_revision, &revision)
        && exact_outline_hex(captured_generation, &generation.to_be_bytes())
}

fn exact_outline_hex(text: &str, expected: &[u8]) -> bool {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    text.len() == expected.len() * 2 && text.as_bytes().chunks_exact(2).zip(expected).all(|(pair, byte)| {
        pair[0] == HEX[usize::from(byte >> 4)] && pair[1] == HEX[usize::from(byte & 15)]
    })
}
`;

const nativeTest = `    #[test]
    fn outline_actions_keep_the_rendered_document_frontier() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️presentation-authority.json")).unwrap();
        let surface = fixture["surface"].as_str().unwrap();
        let view = fixture["view"].as_str().unwrap();
        let epoch = fixture["epoch"].as_str().unwrap();
        let baseline = fixture["generation"].as_str().unwrap();
        let expected = fixture["revisionTail"].as_u64().unwrap() as u8;
        let mut current_revision = [0; 32];
        current_revision[31] = expected;
        for case in fixture["cases"].as_array().unwrap() {
            let presented_surface = case["surface"].as_str().unwrap_or(surface);
            let captured_epoch = case["epoch"].as_str().unwrap_or(epoch);
            let captured_generation = case["generation"].as_str().unwrap_or(baseline);
            let current_generation = u64::from_str_radix(case["currentGeneration"].as_str().unwrap_or(baseline), 16).unwrap();
            let mut captured_revision = current_revision;
            captured_revision[31] = case["revisionTail"].as_u64().unwrap_or(u64::from(expected)) as u8;
            let revision = outline_anchor(presented_surface, view, Some(captured_revision));
            let anchor = match case["encoding"].as_str() {
                Some("omit-revision") => format!("{presented_surface}:{view}:@{captured_generation}.{captured_epoch}"),
                Some("short-generation") => format!("{revision}@{}.{captured_epoch}", &captured_generation[1..]),
                Some("uppercase-revision") => {
                    let (address, hash) = revision.rsplit_once(':').unwrap();
                    format!("{address}:{}@{captured_generation}.{captured_epoch}", hash.to_ascii_uppercase())
                },
                Some("no-generation") => format!("{revision}@{captured_epoch}"),
                Some("no-view-separator") => format!("{presented_surface}:{}@{captured_generation}.{captured_epoch}", revision.rsplit_once(':').unwrap().1),
                None => outline_presentation_anchor(presented_surface, view, captured_revision, u64::from_str_radix(captured_generation, 16).unwrap(), captured_epoch),
                Some(other) => panic!("unknown presentation fixture {other}"),
            };
            assert_eq!(outline_presentation_is_current(&anchor, surface, current_revision, current_generation, epoch),
                case["expected"].as_bool().unwrap(), "{}", case["name"]);
        }
    }

`;

const planBefore = `let outline = cfg.window.and_then(|window| {
        let anchor = format!("{}@{}", semio_s_artifact_bim_model_interaction::editor::bim::interaction::outline::outline_anchor("plan", &plan::active_view(snapshot, &config).unwrap_or_default(), doc.committed_render_operation().map(|operation| operation.canonical_base_revision)), window.presentation_epoch());`;
const planAfter = `let outline = cfg.window.zip(doc.committed_render_operation()).and_then(|(window, operation)| {
        let anchor = semio_s_artifact_bim_model_interaction::editor::bim::interaction::outline::outline_presentation_anchor(
            "plan", &plan::active_view(snapshot, &config).unwrap_or_default(), operation.canonical_base_revision,
            operation.generation.0, &window.presentation_epoch(),
        );`;
const sectionBefore = `let anchor = format!("{}@{}", semio_s_artifact_bim_model_interaction::editor::bim::interaction::outline::outline_anchor(section::SURFACE_ID, view, Some(revision)), cfg.window?.presentation_epoch());`;
const sectionAfter = `let anchor = semio_s_artifact_bim_model_interaction::editor::bim::interaction::outline::outline_presentation_anchor(
                    section::SURFACE_ID, view, revision, operation.generation.0, &cfg.window?.presentation_epoch(),
                );`;
const commandBefore = `    if cfg.window.is_none_or(|window| ctx.view.as_ref().and_then(|view| view.window_id.as_deref()) != Some(window.window_id()) || payload.anchor.rsplit_once('@').is_none_or(|(_, epoch)| epoch != window.presentation_epoch())) {
        return Err(Fault::from("bim-outline-page-stale"));
    }`;
const commandAfter = `    let stale = || Fault::from("bim-outline-page-stale");
    let operation = doc.operation_optional().ok_or_else(stale)?;
    let window = cfg.window.ok_or_else(stale)?;
    use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::{plan, section};
    let surface = match window.window_kind_id() {
        plan::WINDOW_KIND_ID => "plan",
        section::WINDOW_KIND_ID => section::SURFACE_ID,
        _ => return Err(stale()),
    };
    if ctx.view.as_ref().and_then(|view| view.window_id.as_deref()) != Some(window.window_id())
        || !semio_s_artifact_bim_model_interaction::editor::bim::interaction::outline::outline_presentation_is_current(
            &payload.anchor, surface, operation.canonical_base_revision, operation.generation, &window.presentation_epoch(),
        ) {
        return Err(stale());
    }`;

await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(resolve("node_modules", "tree-sitter-wasms", "out", "tree-sitter-rust.wasm")));
const changes: { path: string; before: string | null; after: string; stage: string; source: "object" }[] = [];
const output = new Map<string, Buffer>();
const sourceRow = (suffix: string) => {
    const rows = source.filter(row => row.path.endsWith(suffix));
    assert.equal(rows.length, 1, suffix);
    return rows[0]!;
};
function stage(suffix: string, edit: (source: string) => string) {
    const row = sourceRow(suffix);
    const before = readFileSync(join(parent, row.after));
    assert.equal(sha(before), row.after, row.path);
    const after = Buffer.from(edit(before.toString("utf8")));
    const original = parser.parse(before.toString("utf8"));
    const staged = parser.parse(after.toString("utf8"));
    assert.ok(original && staged && !original.rootNode.hasError() && !staged.rootNode.hasError(), row.path);
    original.delete();
    staged.delete();
    const pin = sha(after);
    changes.push({ path: row.path, before: row.after, after: pin, stage: row.stage, source: "object" });
    output.set(pin, after);
}

stage("🌳️canvas-outline/🦀️.rs", value => replaceExact(
    replaceExact(value, "\n#[cfg(test)]\nmod tests {", functions + "\n#[cfg(test)]\nmod tests {"),
    "    #[test]\n    fn addressability_matches_public_invocation_wire_vectors()", nativeTest + "    #[test]\n    fn addressability_matches_public_invocation_wire_vectors()",
));
stage("🖥️play-app/🦀️.rs", value => replaceExact(replaceExact(value, planBefore, planAfter), sectionBefore, sectionAfter));
stage("🌳️outline-page/🦀️.rs", value => replaceExact(replaceExact(value, "_doc: &ArtifactView", "doc: &ArtifactView"), commandBefore, commandAfter));
const outline = sourceRow("🌳️canvas-outline/🦀️.rs");
const fixture = readFileSync(join(ticket, "bim-outline-document-authority.vectors.json"));
const fixturePin = sha(fixture);
changes.push({ path: dirname(outline.path) + "/🧫️presentation-authority.json", before: null, after: fixturePin, stage: outline.stage, source: "object" });
output.set(fixturePin, fixture);
mkdirSync(target, { recursive: true });
for (const [pin, bytes] of output) {
    const file = join(target, pin);
    try { writeFileSync(file, bytes, { flag: "wx" }); }
    catch (error) {
        if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
        assert.deepEqual(readFileSync(file), bytes, pin);
    }
}
const receipt = Buffer.from(JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes }, null, 2) + "\n");
const receiptTemp = join(target, ".review-" + crypto.randomUUID());
writeFileSync(receiptTemp, receipt, { flag: "wx" });
renameSync(receiptTemp, join(target, "review.json"));
console.log(JSON.stringify({ pin: sha(receipt), files: changes.length, parent: sha(review) }));
