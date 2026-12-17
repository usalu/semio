import assert from "node:assert/strict";
import { clipboardCandidate } from "./clipboard-png-text-candidate.ts";
import { buildPasteAnimatedFeed } from "./clipboard-animated-feed-candidate.ts";
import { sha } from "./apng-static-policy-bundle.ts";

const root = "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const pastePath = root + "📋️clipboard/📌️paste/🦀️.rs";
const layerPath = root + "🎞️reserved-import/🦀️.rs";
const replace = (text: string, from: string, to: string) => {
  assert.equal(text.split(from).length, 2, "Paste source anchor changed: " + from.slice(0, 100));
  return text.replace(from, to);
};

export async function buildPasteAnimatedPublication() {
  const bundle = await clipboardCandidate();
  const feed = await buildPasteAnimatedFeed();
  assert.equal(feed.sha256, "38da95ba655c99c89f99ab2652384a7f7ceb4af7dd36c19bf3f01ceaede9bdca");
  let paste = bundle.changed.get(pastePath)!;
  let layer = await Bun.file(layerPath).text();
  assert.equal(sha(paste), "79fd6fd8b81d55978fb4ada11570012581806e916b94db1a14eec3069dc2db02");
  assert.equal(sha(layer), "052dc9727a8f9d901ed5d28ef487250523854a850aca679f4da228c9d8bf72a8");

  const layerAnchor = " fn step_value<'a>(&'a mut self,request:&mut Request,cx:&mut StepContext<'_>)->Turn<'a>{";
  layer = replace(layer, layerAnchor, `
  pub(super) fn layer_completion_started(&self) -> bool {
   self.completed || self.emission.is_some()
  }

  pub(super) fn complete_layer_fault(&mut self, request: &Request, fault: &mut Option<semio_plugin::Fault>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
   if !self.completed && (self.emission.is_none() || !self.construction.terminal_is_empty()) {
    let bytes = std::mem::size_of::<Option<semio_plugin::Fault>>() + std::mem::size_of::<Option<Emission>>();
    semio_framework_job::admit_original_construction_resumable(cx, &mut self.construction, &mut self.emission, OriginalConstructionDemand { items: 1, copy_bytes: bytes, capacity_bytes: 0, release_bytes: 0, depth: 1 }, 1, |_, _| {
     let result = fault.take().ok_or_else(import_invalid).map(|fault| {
      let progress = semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() };
      ((Err(fault), EphemeralEmit::default()), progress)
     });
     RetainedWorkOutcome { result, work: 1 }
    })?;
    return Ok(false);
   }
   request.completion.complete_emit_original(&mut self.emission, &mut self.completed, cx)
  }

`.slice(1) + layerAnchor);

  paste = replace(paste, "base64_ingress::{Base64Ingress, PngIngress}", "base64_ingress::{Base64Ingress, PastePngDecodeStep, PngIngress}");
  paste = replace(paste, "EditorApp, app::ArtifactReservedWork};", "EditorApp, Fault, FaultOrigin, app::ArtifactReservedWork};\nuse semio_plugin_decl_clipboard_staging::ClipboardFaultStage;");
  paste = replace(paste, "    layer: RasterImportJob,\n    closing:", `    layer: RasterImportJob,
    animation_birth: OriginalConstructionAdmission,
    animation_refusal: Option<ClipboardFaultStage>,
    animation_fault: Option<Fault>,
    animation_retirement: RetainedCloneClose,
    closing:`);
  const decodeStart = paste.indexOf("    fn decode(&mut self,");
  const decodeEnd = paste.indexOf("    fn step_value<'a>", decodeStart);
  assert(decodeStart >= 0 && decodeEnd > decodeStart);
  const oldDecode = paste.slice(decodeStart, decodeEnd);
  let decode = replace(oldDecode, "Result<bool, OriginalTurnFailure>", "Result<PastePngDecodeStep, OriginalTurnFailure>");
  decode = replace(decode, "self.png.advance_started_decoder(cx)", "self.png.advance_paste_decoder(cx)");
  assert.equal(decode.split("Ok(false)").length, 3);
  decode = decode.replaceAll("Ok(false)", "Ok(PastePngDecodeStep::Pending)");
  paste = replace(paste, oldDecode, decode + `    fn advance_animation_refusal(&mut self, request: &Request, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !request.completion.has_mounted_consumer() {
            return Err(invalid("Raster paste completion consumer is absent").into());
        }
        if self.animation_refusal.is_none() || !self.animation_birth.terminal_is_empty() {
            let bytes = size_of::<Option<ClipboardFaultStage>>();
            semio_framework_job::admit_original_construction_resumable(cx, &mut self.animation_birth, &mut self.animation_refusal,
                OriginalConstructionDemand { items: 1, copy_bytes: bytes, capacity_bytes: 0, release_bytes: 0, depth: 1 }, 1, |_, _| {
                    let fault = ClipboardFaultStage::new(FaultOrigin::App, "raster.import.animated-png", "Animated PNG is not supported by the Raster editor");
                    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() };
                    RetainedWorkOutcome { result: Ok((fault, progress)), work: 1 }
                })?;
            return Ok(false);
        }
        if !self.layer.layer_completion_started() && self.animation_fault.is_none()
            && !self.animation_refusal.as_mut().unwrap().take_step(&mut self.animation_fault, cx)? {
            return Ok(false);
        }
        self.layer.complete_layer_fault(request, &mut self.animation_fault, cx)
    }

`);
  paste = replace(paste, "            self.decode(request, cx)?;", `            if self.decode(request, cx)? == PastePngDecodeStep::Animated && self.advance_animation_refusal(request, cx)? {
                return JobOutcomeBorrow::admit_complete(cx, None, None).map_err(Into::into);
            }`);
  paste = replace(paste, "        self.layer.begin_close();", `        self.layer.begin_close();
        if let Some(stage) = self.animation_refusal.as_mut() { stage.begin_close(); }`);
  paste = replace(paste, "for admission in [&self.birth, &self.ingress.construction, &self.png.construction]", "for admission in [&self.birth, &self.ingress.construction, &self.png.construction, &self.animation_birth]");
  paste = replace(paste,
    "if !self.birth.terminal_is_empty() || !self.ingress.construction.terminal_is_empty() || !self.png.construction.terminal_is_empty() {\n            let admission = if !self.birth.terminal_is_empty() { &mut self.birth } else if !self.ingress.construction.terminal_is_empty() { &mut self.ingress.construction } else { &mut self.png.construction };",
    "if let Some(admission) = [&mut self.birth, &mut self.ingress.construction, &mut self.png.construction, &mut self.animation_birth].into_iter().find(|admission| !admission.terminal_is_empty()) {");
  paste = replace(paste, "            && self.failure.is_none() && self.failure_close.is_empty()", "            && self.animation_birth.terminal_is_empty() && self.failure.is_none() && self.failure_close.is_empty()");
  paste = replace(paste, "        if !self.png.empty() { return self.png.close_demands(body); }", `        if let Some(stage) = self.animation_refusal.as_ref().filter(|stage| !stage.terminal_is_empty()) {
            return stage.close_demand(body);
        }
        if self.animation_fault.is_some() || !self.animation_retirement.is_empty() {
            return self.animation_retirement.next_owner_demands::<Fault>(self.animation_fault.is_some(), &None, body);
        }
        if !self.png.empty() { return self.png.close_demands(body); }`);
  paste = replace(paste, "        } else if !self.png.empty() {", `        } else if let Some(stage) = self.animation_refusal.as_mut().filter(|stage| !stage.terminal_is_empty()) {
            stage.close_step(cx)?
        } else if self.animation_fault.is_some() || !self.animation_retirement.is_empty() {
            close_original_effect_step(cx, demand, |effect| {
                if self.animation_retirement.is_empty() {
                    let turn = self.animation_retirement.begin_granted(&mut self.animation_fault, effect);
                    RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into) })
                } else {
                    self.animation_retirement.step_granted(body, effect)
                }
            })?
        } else if !self.png.empty() {`);
  paste = replace(paste, "            && self.png.empty() && self.ingress.empty()", `            && self.animation_refusal.as_ref().is_none_or(ClipboardFaultStage::terminal_is_empty)
            && self.animation_fault.is_none() && self.animation_retirement.is_empty()
            && self.png.empty() && self.ingress.empty()`);
  const changed = new Map(bundle.changed);
  changed.set(feed.path, feed.source);
  changed.set(pastePath, paste);
  changed.set(layerPath, layer);
  return changed;
}

if (import.meta.main) {
  const changed = await buildPasteAnimatedPublication();
  for (const [path, content] of changed) console.log(sha(content), path);
  console.log("Generated the original-owner Paste refusal candidate; no Rust or browser executed");
}
