import assert from "node:assert/strict";
import { clipboardCandidate } from "./clipboard-png-text-candidate.ts";
import { ingress, sha } from "./apng-static-policy-bundle.ts";
import { apng } from "./apng-two-frame.ts";

const replace = (text: string, from: string, to: string) => {
  assert.equal(text.split(from).length, 2, "PNG ingress source anchor changed");
  return text.replace(from, to);
};

export async function buildPasteAnimatedFeed() {
  const prior = await clipboardCandidate();
  const original = prior.changed.get(ingress);
  assert(original && sha(original) === "5d45d9e0447dc61b9339163cc0667695850c517d6777b27e5f869d8820d95f49");
  let source = replace(original, "#[derive(Default)]\npub struct PngIngress", `
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PastePngDecodeStep {
 Pending,
 Ready,
 Animated,
}

#[derive(Default)]
pub struct PngIngress`.trimStart());
  source = replace(source, "   if self.phase==0 { return self.advance_decoding(cx); }", "   if self.phase==0 { return self.advance_decoding(cx, false); }");
  source = replace(source, " fn advance_decoding(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{", `
 pub fn advance_paste_decoder(&mut self, cx: &mut StepContext<'_>) -> Result<PastePngDecodeStep, OriginalTurnFailure> {
  if self.phase != 0 {
   return self.advance_started_decoder(cx).map(|ready| if ready { PastePngDecodeStep::Ready } else { PastePngDecodeStep::Pending });
  }
  if self.job.is_none() {
   return Err(ValueError::invariant("Raster PNG decode owner is absent").into());
  }
  if !self.paste_animation_detected() {
   self.advance_decoding(cx, true)?;
  }
  Ok(if self.paste_animation_detected() { PastePngDecodeStep::Animated } else { PastePngDecodeStep::Pending })
 }
 fn paste_animation_detected(&self) -> bool {
  matches!(self.failure.as_ref(), Some(PngDecodeError::Animated))
 }
 fn advance_decoding(&mut self, cx: &mut StepContext<'_>, retain_animated: bool) -> Result<bool, OriginalTurnFailure> {`.slice(1));
  const refusal = "    Err(error)=>{cx.consume_retained(job.last_turn_progress())?;let primary=png_refusal(&error);self.failure=Some(error);return Err(primary.into());}";
  source = replace(source, refusal, `     Err(error) => {
      cx.consume_retained(job.last_turn_progress())?;
      if retain_animated && matches!(&error, PngDecodeError::Animated) {
       self.failure = Some(error);
       return Ok(false);
      }
      let primary = png_refusal(&error);
      self.failure = Some(error);
      return Err(primary.into());
     }`);
  const fixture = Array.from(apng).join(",");
  const test = `
 #[test]
 fn original_paste_feed_latches_animated_after_real_decode_debits() {
  let mut source = vec![${fixture}];
  let pointer = source.as_ptr();
  let mut caller = OriginalWorkFixture::new();
  let grant = OriginalWorkFixture::stock();
  let mut owner = PngIngress::default();
  for _ in 0..100 {
   if owner.started() { break }
   caller.work_turn(grant, 4096, |cx| {
    owner.begin_borrowed_bytes(&mut source, cx)?;
    Ok(())
   }).unwrap();
  }
  assert!(source.is_empty());
  assert_eq!(owner.job.as_ref().unwrap().source().as_ptr(), pointer);
  caller.work_turn(grant, 0, |cx| {
   assert_eq!(owner.advance_paste_decoder(cx)?, PastePngDecodeStep::Pending);
   Ok(())
  }).unwrap();
  for _ in 0..10000 {
   if owner.paste_animation_detected() { break }
   caller.work_turn(grant, 4096, |cx| {
    assert_ne!(owner.advance_paste_decoder(cx)?, PastePngDecodeStep::Ready);
    Ok(())
   }).unwrap();
  }
  assert!(owner.paste_animation_detected());
  caller.work_turn(grant, 0, |cx| {
   assert_eq!(owner.advance_paste_decoder(cx)?, PastePngDecodeStep::Animated);
   Ok(())
  }).unwrap();
  assert!(owner.image.is_none() && owner.metadata.is_none() && owner.properties.is_none());
  for _ in 0..10000 {
   if owner.empty() && owner.construction.terminal_is_empty() { break }
   caller.work_turn(grant, 4096, |cx| {
    if !owner.construction.terminal_is_empty() {
     owner.construction.close_step(cx)?;
    } else {
     let demand = owner.close_demands(cx.retained_grant().maximum_copy_bytes)?;
     semio_framework_job::close_original_effect_step(cx, demand, |effect| owner.close_step(effect.grant().maximum_copy_bytes, effect))?;
    }
    Ok(())
   }).unwrap();
  }
  assert!(owner.empty() && owner.construction.terminal_is_empty());
  caller.finish();
 }
`;
  source = replace(source, "\n}\n\nuse semio_framework_pixels::{RasterImage", test + "\n}\n\nuse semio_framework_pixels::{RasterImage");
  assert(source.indexOf("cx.consume_retained(job.last_turn_progress())?", source.indexOf("fn advance_decoding")) < source.indexOf("if retain_animated"));
  assert(source.includes("return self.advance_decoding(cx, false)"));
  return { path: ingress, source, base: sha(original), sha256: sha(source) };
}

if (import.meta.main) {
  const { path, base, sha256 } = await buildPasteAnimatedFeed();
  console.log("Staged ingress typed feed and original-work fixture", { path, base, sha256 });
}
