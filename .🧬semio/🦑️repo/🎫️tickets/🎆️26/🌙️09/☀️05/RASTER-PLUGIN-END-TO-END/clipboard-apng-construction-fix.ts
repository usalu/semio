import assert from "node:assert/strict";
import { buildPasteAnimatedPublication } from "./clipboard-animated-publication-candidate.ts";

const digest = (source: string) => new Bun.CryptoHasher("sha256").update(source).digest("hex");
function replace(source: string, before: string, after: string) {
  assert.equal(source.split(before).length, 2, "Clipboard construction anchor changed");
  return source.replace(before, after);
}

export function repairClipboardConstruction(input: ReadonlyMap<string, string>) {
  const sources = new Map(input);
  const pastePath = [...sources.keys()].find(path => path.endsWith("📋️clipboard/📌️paste/🦀️.rs"));
  const layerPath = [...sources.keys()].find(path => path.endsWith("🎞️reserved-import/🦀️.rs"));
  assert(pastePath && layerPath);
  let paste = sources.get(pastePath)!;
  let layer = sources.get(layerPath)!;
  assert.equal(digest(paste), "862828a4a6c7009dd13e8b3753b301a46ae298dac395a11a1912270645b5e206");
  assert.equal(digest(layer), "ac250a43d0d3d4d6554c58c7959ac156912afb1f5f30e811ddc55a936ff4dd2f");

  paste = replace(paste, "    animation_refusal: Option<ClipboardFaultStage>,", "    animation_refusal: Option<ClipboardFaultStage>,\n    animation_refusal_ready: bool,");
  paste = replace(paste,
    "if self.animation_refusal.is_none() || !self.animation_birth.terminal_is_empty() {\n            let bytes = size_of::<Option<ClipboardFaultStage>>();\n            semio_framework_job::admit_original_construction_resumable(",
    "if !self.animation_refusal_ready {\n            let bytes = size_of::<Option<ClipboardFaultStage>>() + size_of::<bool>();\n            self.animation_refusal_ready = semio_framework_job::admit_original_construction_resumable(");
  paste = replace(paste,
    "                })?;\n            return Ok(false);\n        }\n        if !self.layer.layer_completion_started()",
    "                })?;\n            if !self.animation_refusal_ready { return Ok(false); }\n        }\n        if !self.layer.layer_completion_started()");

  layer = replace(layer, " completed:bool,", " completed:bool,\n fault_emission_ready:bool,");
  layer = replace(layer, "   self.completed || self.emission.is_some()", "   self.completed || self.fault_emission_ready || self.emission.is_some()");
  layer = replace(layer,
    "if !self.completed && (self.emission.is_none() || !self.construction.terminal_is_empty()) {\n    let bytes = std::mem::size_of::<Option<semio_plugin::Fault>>() + std::mem::size_of::<Option<Emission>>();\n    semio_framework_job::admit_original_construction_resumable(",
    "if !self.completed && !self.fault_emission_ready {\n    let bytes = std::mem::size_of::<Option<semio_plugin::Fault>>() + std::mem::size_of::<Option<Emission>>() + std::mem::size_of::<bool>();\n    self.fault_emission_ready = semio_framework_job::admit_original_construction_resumable(");
  layer = replace(layer,
    "    })?;\n    return Ok(false);\n   }\n   request.completion.complete_emit_original(&mut self.emission, &mut self.completed, cx)",
    "    })?;\n    if !self.fault_emission_ready { return Ok(false); }\n   }\n   request.completion.complete_emit_original(&mut self.emission, &mut self.completed, cx)");
  sources.set(pastePath, paste);
  sources.set(layerPath, layer);
  return sources;
}

if (import.meta.main) {
  const original = await buildPasteAnimatedPublication();
  const repaired = repairClipboardConstruction(original);
  for (const [path, source] of repaired) {
    if (original.get(path) !== source) console.log(JSON.stringify({ path, base: digest(original.get(path)!), sha256: digest(source) }));
  }
}
