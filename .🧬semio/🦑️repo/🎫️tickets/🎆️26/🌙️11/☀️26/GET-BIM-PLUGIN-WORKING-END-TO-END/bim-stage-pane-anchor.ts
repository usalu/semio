import assert from "node:assert/strict";
import { readFileSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
const ticket = import.meta.dirname, gen = join(ticket, "🗑️generated"), parent = join(gen, "schedule-outline-disabled-stable-presented-paint"), out = join(gen, "bim-pane-anchor-stage");
const sha = (x: string | Uint8Array) => Bun.SHA256.hash(x, "hex");
const receipt = readFileSync(join(parent, "review.json"));
assert.equal(sha(receipt), "127468bf6336eb2c16242a7cf6c46276cb1c67c39fd450c2730d503fd64e0d1f");
const rows = JSON.parse(receipt.toString()).changes as {path:string;after:string;stage:string}[];
const native = readFileSync(join(gen,"bim-candidate-source-1625.json"));
assert.equal(sha(native),"94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01");
const root = JSON.parse(native.toString()).root;
const changes: {path:string;before:string;after:string;source:string;stage:string}[] = [];
mkdirSync(out,{recursive:true});
function stage(suffix:string, edit:(source:string)=>string) {
  const matches=rows.filter(r=>r.path.endsWith(suffix));
  assert.equal(matches.length,1,suffix);
  const row=matches[0]!, bytes=readFileSync(join(parent,row.after));
  assert.equal(sha(bytes),row.after);
  const output=edit(bytes.toString()), after=sha(output);
  writeFileSync(join(out,after),output);
  changes.push({path:row.path,before:row.after,after,source:"object",stage:row.stage});
}
function replace(source:string,a:string,b:string) {
  assert.equal(source.split(a).length,2,a);
  return source.replace(a,b);
}
stage("window/🫧️transient/🦀️.rs", value => {
  value=replace(value,"window_id:self.window_id.clone(),window_kind_id:self.window_kind_id,generation:self.generation,document_generation:self.document_generation,snapshot:","window_id:self.window_id.clone(),window_kind_id:self.window_kind_id,generation:self.generation,document_generation:self.document_generation,pane_epoch:self.pane_epoch,snapshot:");
  value=replace(value,"pub struct WindowTransientSnapshot {\n","pub struct WindowTransientSnapshot {\n    pane_epoch: Option<NonZeroU64>,\n");
  value=replace(value,"impl WindowTransientSnapshot {\n    pub fn document_generation",`impl WindowTransientSnapshot {
    /// 🌱️ Selects the captured pane incarnation when authenticated lifecycle is available.
    pub fn pane_presentation_epoch(snapshot: Option<&Self>, window_id: Option<&str>) -> Option<Option<u64>> {
        const ENABLED: bool = false;
        if !ENABLED { return Some(None); }
        let snapshot = snapshot?;
        if Some(snapshot.window_id.as_str()) != window_id { return None; }
        Some(Some(snapshot.pane_epoch?.get()))
    }

    pub fn document_generation`);
  value=replace(value,"window_kind_id:O::WINDOW_KIND_ID,generation,document_generation,snapshot,mutation_issuer}","window_kind_id:O::WINDOW_KIND_ID,generation,document_generation,pane_epoch:partition.pane_epoch.captured(),snapshot,mutation_issuer}");
  value=replace(value,"generation: partition.store.generation_now(), document_generation, snapshot,mutation_issuer","generation: partition.store.generation_now(), document_generation, pane_epoch: partition.pane_epoch.captured(), snapshot,mutation_issuer");
  return replace(value,"document_generation:authority.snapshot.document_generation,snapshot,mutation_issuer:","document_generation:authority.snapshot.document_generation,pane_epoch:authority.pane_epoch,snapshot,mutation_issuer:");
});
const ctxPath="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📮️dispatch-context/🦀️.rs";
assert.equal(rows.filter(r=>r.path===ctxPath).length,0);
let ctx=readFileSync(join(root,ctxPath),"utf8"), ctxBefore=sha(ctx);
ctx=replace(ctx,"#[derive(Default)]\n","/// 🪟️ The pane presentation captured for one BIM command.\n#[derive(Clone, Copy)]\npub struct BimPanePresentationEpoch(pub Option<Option<u64>>);\n\nimpl Default for BimPanePresentationEpoch {\n    fn default() -> Self { Self(semio_plugin::WindowTransientSnapshot::pane_presentation_epoch(None, None)) }\n}\n\n#[derive(Default)]\n");
ctx=replace(ctx,"    pub window_transient: crate::editor::bim::transient::BimWindowTransient,","    pub pane_presentation_epoch: BimPanePresentationEpoch,\n    pub window_transient: crate::editor::bim::transient::BimWindowTransient,");
ctx=replace(ctx,"            window_transient: Default::default(),","            pane_presentation_epoch: Default::default(),\n            window_transient: Default::default(),");
let pin=sha(ctx); writeFileSync(join(out,pin),ctx);
changes.push({path:ctxPath,before:ctxBefore,after:pin,source:"object",stage:"plugin"});
stage("io-and-retained-commands/🦀️.rs",value=>replace(value,
"        ctx.gestures = Some(self.owner.clone());",
"        ctx.pane_presentation_epoch = semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimPanePresentationEpoch(semio_plugin::WindowTransientSnapshot::pane_presentation_epoch(input.context.and_then(|context| context.window_transient.as_ref()), view.and_then(|view| view.window_id.as_deref())));\n        ctx.gestures = Some(self.owner.clone());"));
const helpers=`
/// 🪟️ Adds the captured pane identity without changing anchors while lifecycle is disabled.
pub fn outline_pane_anchor(anchor: String, window_id: &str, epoch: Option<Option<u64>>) -> Option<String> {
    match epoch? {
        None => Some(anchor),
        Some(epoch) => {
            use std::fmt::Write;
            let mut suffix = format!("~{epoch:016x}.");
            for byte in window_id.as_bytes() { write!(&mut suffix, "{byte:02x}").ok()?; }
            Some(anchor + &suffix)
        }
    }
}

/// 🔎️ Validates the exact captured pane before the document and config frontier.
pub fn outline_pane_is_current(anchor: &str, window_id: &str, epoch: Option<Option<u64>>, surface: &str, revision: [u8; 32], generation: u64, window_epoch: &str) -> bool {
    let Some(epoch) = epoch else { return false };
    let base = match epoch {
        None => anchor,
        Some(_) => {
            let Some(suffix) = outline_pane_anchor(String::new(), window_id, Some(epoch)) else { return false };
            let Some(base) = anchor.strip_suffix(suffix.as_str()) else { return false };
            base
        }
    };
    outline_presentation_is_current(base, surface, revision, generation, window_epoch)
}
`;
stage("canvas-outline/🦀️.rs",value=>replace(value,"\n#[cfg(test)]\nmod tests {",helpers+"\n#[cfg(test)]\nmod tests {"));
stage("outline-page/🦀️.rs",value=>replace(replace(value,"outline_presentation_is_current(","outline_pane_is_current("),
"            &payload.anchor, surface, operation.canonical_base_revision, operation.generation, &window.presentation_epoch(),",
"            &payload.anchor, window.window_id(), ctx.pane_presentation_epoch.0, surface, operation.canonical_base_revision, operation.generation, &window.presentation_epoch(),"));
stage("play-app/🦀️.rs", value => {
  const typ="cursor: &semio_s_artifact_bim_model_dispatch_context::editor::bim::transient::BimWindowTransient";
  assert.equal(value.split(typ).length,4);
  value=value.replaceAll(typ,typ+", pane_epoch: Option<Option<u64>>");
  value=replace(value,"plan_body(instance, doc, cfg, view_state, utility, elements, outline_selected, hover, preview, cursor)","plan_body(instance, doc, cfg, view_state, utility, elements, outline_selected, hover, preview, cursor, pane_epoch)");
  value=replace(value,"section_body(instance, snapshot, doc, cfg, view_state, utility, elements, outline_selected, hover, preview, cursor, &mut freshness)","section_body(instance, snapshot, doc, cfg, view_state, utility, elements, outline_selected, hover, preview, cursor, pane_epoch, &mut freshness)");
  value=replace(value,"                let offset = cursor.outline_offset(&anchor);","                let anchor = semio_s_artifact_bim_model_interaction::editor::bim::interaction::outline::outline_pane_anchor(anchor, window, pane_epoch)?;\n                let offset = cursor.outline_offset(&anchor);");
  value=replace(value,"        layer.outline_json(snapshot, labels, view_state.locale, &anchor, cursor.outline_offset(&anchor), outline_selected)","        let anchor = semio_s_artifact_bim_model_interaction::editor::bim::interaction::outline::outline_pane_anchor(anchor, window.window_id(), pane_epoch)?;\n        layer.outline_json(snapshot, labels, view_state.locale, &anchor, cursor.outline_offset(&anchor), outline_selected)");
  const tail="&Default::default(), &Default::default())";
  assert.equal(value.split(tail).length,3);
  value=value.replaceAll(tail,"&Default::default(), &Default::default(), semio_plugin::WindowTransientSnapshot::pane_presentation_epoch(None, None))");
  return replace(value,"&hover_ids(interaction, BIM_ELEMENT_DOMAIN), &preview, &cursor)","&hover_ids(interaction, BIM_ELEMENT_DOMAIN), &preview, &cursor, semio_plugin::WindowTransientSnapshot::pane_presentation_epoch(transient.window, view_state.window_id.as_deref()))");
});
const review=JSON.stringify({schema:"semio.bim.source-layer-review/v1",changes,parent:sha(receipt),nativePin:sha(native)},null,2)+"\n";
writeFileSync(join(out,"review.json"),review);
console.log(JSON.stringify({pin:sha(review),files:changes.length}));
