import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {build,ingress,sha} from "./apng-static-policy-bundle.ts";
import {png,raw,values} from "./png-text-reference.ts";
const paste="✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📋️clipboard/📌️paste/🦀️.rs";
const once=(text:string,from:string,to:string)=>{assert.equal(text.split(from).length,2,`anchor: ${from}`);return text.replace(from,to)};
export async function clipboardCandidate(){
 const bundle=await build();let source=bundle.changed.get(ingress)!;
 source=once(source,"  if self.phase==0 { return self.advance_decoding(cx); }\n  if cx.fuel_remaining()==0", "   self.advance_started_decoder(cx)\n  }\n  pub fn advance_started_decoder(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{\n   if let Some(error)=self.failure.as_ref(){return Err(png_refusal(error).into())}\n   if self.phase==5{return Ok(true)}\n   if self.job.is_none(){return Err(ValueError::invariant(\"Raster PNG decode owner is absent\").into())}\n   if self.phase==0 { return self.advance_decoding(cx); }\n   if cx.fuel_remaining()==0");
 const first=source.indexOf(" pub fn advance_clipboard_decoder(");const last=source.indexOf(" pub fn close_demands(",first);assert(first>=0&&last>first);source=source.slice(0,first)+source.slice(last);
 const originalPaste=await readFile(paste,"utf8");assert.equal(sha(originalPaste),"bb5e614b530b9622ffa9d46cf7a096ee45262dacfdcf0b312fa9ea26ba3a88a9","paste source changed");let changedPaste=once(originalPaste,"self.png.advance_clipboard_decoder(cx)","self.png.advance_started_decoder(cx)");
 const literal=(b:Uint8Array)=>Array.from(b).join(",");
 const expected=values.map(v=>`(${JSON.stringify(v.key)}.to_owned(),${JSON.stringify(v.value)}.to_owned())`).join(",");
 const test=`
 #[test]
 fn original_clipboard_decoder_preserves_ordered_png_text_and_closes(){
  let mut source=vec![${literal(png)}];let pointer=source.as_ptr();let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();let mut owner=PngIngress::default();
  for _ in 0..100 {if owner.started(){break}caller.work_turn(grant,4096,|cx|{owner.begin_borrowed_bytes(&mut source,cx)?;Ok(())}).unwrap();}
  assert!(source.is_empty());assert_eq!(owner.job.as_ref().unwrap().source().as_ptr(),pointer);
  for _ in 0..200000 {if owner.phase==3{break}caller.work_turn(grant,4096,|cx|{owner.advance_started_decoder(cx)?;Ok(())}).unwrap();}
  assert_eq!(owner.phase,3);caller.work_turn(grant,0,|cx|{assert!(!owner.advance_started_decoder(cx)?);Ok(())}).unwrap();assert_eq!(owner.phase,3);
  for _ in 0..200000 {if owner.ready(){break}caller.work_turn(grant,4096,|cx|{owner.advance_started_decoder(cx)?;Ok(())}).unwrap();}
  assert!(owner.ready());assert_eq!(owner.metadata.as_ref().unwrap(),&vec![${expected}]);assert_eq!(owner.image.as_ref().unwrap().pixels,vec![${literal(raw)}]);
  caller.work_turn(grant,0,|cx|{let demand=owner.close_demands(cx.retained_grant().maximum_copy_bytes)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|owner.close_step(effect.grant().maximum_copy_bytes,effect))?;Ok(())}).unwrap();assert!(!owner.empty());
  for _ in 0..100000 {if owner.empty()&&owner.construction.terminal_is_empty(){break}caller.work_turn(grant,4096,|cx|{if !owner.construction.terminal_is_empty(){owner.construction.close_step(cx)?;return Ok(())}let demand=owner.close_demands(cx.retained_grant().maximum_copy_bytes)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|owner.close_step(effect.grant().maximum_copy_bytes,effect))?;Ok(())}).unwrap();}
  assert!(owner.empty()&&owner.construction.terminal_is_empty());caller.finish();
 }
`;
 source=once(source,"\n}\n\nuse semio_framework_pixels::{RasterImage",test+"\n}\n\nuse semio_framework_pixels::{RasterImage");
 const changed=new Map(bundle.changed);changed.set(ingress,source);changed.set(paste,changedPaste);
 assert.equal(changed.get(bundle.changed.keys().next().value!),bundle.changed.values().next().value,"generic PNG candidate unchanged");
 return {changed,originalPaste};
}
if(import.meta.main){const {changed}=await clipboardCandidate();for(const [path,content] of changed)console.log(sha(content),path);console.log("Combined in-memory candidate and original-work fixture generated; no native execution.");}
