import { readFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import assert from "node:assert/strict";

export const path = "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎞️reserved-import/📂️file/🦀️.rs";
export const base = "249f50cc951c6b04150adb50971fe3826940f3b07049c28a0aa51e6838559d8b";
export function candidate(original: string): string {
  assert.equal(createHash("sha256").update(original).digest("hex"), base, "source preimage changed");
  let text = original;
  function once(a: string, b: string) {
    assert.equal(text.split(a).length, 2, "source anchor changed");
    text = text.replace(a, b);
  }
  const helper = `fn import_trace_phase(import: &RasterImportJob) -> &'static str {
    if import.decoded { "publication" }
    else if import.png.ready() { "candidate" }
    else if import.png.started() || import.ingress.bytes.is_some() { "png" }
    else if import.ingress.started() { "base64" }
    else { "receiving" }
}
fn import_trace_transition(cx: &StepContext<'_>, before: &'static str, after: &'static str) {
    if before != after { eprintln!("[TRACE] raster-png-import operation={:?} generation={:?} phase={}", cx.operation(), cx.generation(), after); }
}

`;
  once("#[derive(Default)]\nstruct RasterPngFileWork {", helper + "#[derive(Default)]\nstruct RasterPngFileWork {");
  once("        self.import.ingress.begin_at(&mut file.payload, offset, cx)",
`        let diagnostics = semio_framework_job::runtime_diagnostics_enabled();
        let before = diagnostics.then(|| import_trace_phase(&self.import));
        let result = self.import.ingress.begin_at(&mut file.payload, offset, cx);
        if let Some(before) = before { import_trace_transition(cx, before, import_trace_phase(&self.import)); }
        result`);
  once(`        if !self.import.advance_candidate(None, input.snapshot.layers.len(), cx)? {
            return Ok(ArtifactCommandWorkStep::Progress { stage: "raster-import-decode", preview: b"" });
        }
        let emit = self.import.take_layer_emit(cx)?;
        Ok(emit.map_or(ArtifactCommandWorkStep::Pending { stage: "raster-import-publish", preview: b"" }, ArtifactCommandWorkStep::Complete))`,
`        let diagnostics = semio_framework_job::runtime_diagnostics_enabled();
        let before = diagnostics.then(|| import_trace_phase(&self.import));
        let candidate = self.import.advance_candidate(None, input.snapshot.layers.len(), cx);
        if let Some(before) = before { import_trace_transition(cx, before, import_trace_phase(&self.import)); }
        if !candidate? {
            return Ok(ArtifactCommandWorkStep::Progress { stage: "raster-import-decode", preview: b"" });
        }
        let emit = self.import.take_layer_emit(cx)?;
        if diagnostics && emit.is_some() { eprintln!("[TRACE] raster-png-import operation={:?} generation={:?} phase=handoff", cx.operation(), cx.generation()); }
        Ok(emit.map_or(ArtifactCommandWorkStep::Pending { stage: "raster-import-publish", preview: b"" }, ArtifactCommandWorkStep::Complete))`);
  return text;
}
if (import.meta.main) {
  const output = candidate(await readFile(path, "utf8"));
  console.log(JSON.stringify({path, base, candidate: createHash("sha256").update(output).digest("hex"), diagnostic: "existing runtime diagnostics opt-in"}));
}
