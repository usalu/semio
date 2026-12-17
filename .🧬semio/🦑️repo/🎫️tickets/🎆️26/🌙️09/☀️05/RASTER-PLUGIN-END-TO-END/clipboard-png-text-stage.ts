import assert from "node:assert/strict";
import {mkdir,readFile,writeFile,rename} from "node:fs/promises";
import {join,dirname,resolve} from "node:path";
import {clipboardCandidate} from "./clipboard-png-text-candidate.ts";
import {apng} from "./apng-two-frame.ts";
import {build,png,ingress,sha} from "./apng-static-policy-bundle.ts";
const root=import.meta.dir,stage=join(root,"🗑️generated","c2"),base=await build(),candidate=await clipboardCandidate();
const paths=[png,ingress];for(const path of paths){const destination=resolve(stage,"tree",path),temporary=join(dirname(destination),".s");assert(destination.length<=256 && temporary.length<=256,"stage path exceeds 256 characters: "+path);assert.equal(sha(await readFile(path,"utf8")),sha(base.originals.get(path)!),"live source changed: "+path)}
assert(candidate.changed.get(ingress)?.includes("original_clipboard_decoder_preserves_ordered_png_text_and_closes"));
const original=candidate.changed.get(ingress)!;
const anchor="\n}\n\nuse semio_framework_pixels::{RasterImage";
assert.equal(original.split(anchor).length,2);
const test=`
 #[test]
 fn original_clipboard_and_animated_png_ingress_refusal_and_close(){
  original_clipboard_decoder_preserves_ordered_png_text_and_closes();
  for borrowed in [false,true] {
   let mut source=vec![${[...apng].join(",")}];let pointer=source.as_ptr();let mut owned=None;
   if !borrowed{owned=Some(std::mem::take(&mut source));}
   let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();let mut png=PngIngress::default();
   caller.work_turn(grant,0,|cx|{if borrowed{assert!(!png.begin_borrowed_bytes(&mut source,cx)?)}else{assert!(!png.step(&mut owned,cx)?)}Ok(())}).unwrap();
   assert!(!png.started());assert_eq!(if borrowed{source.as_ptr()}else{owned.as_ref().unwrap().as_ptr()},pointer);
   for _ in 0..100 {if png.started(){break}caller.work_turn(grant,4096,|cx|{if borrowed{png.begin_borrowed_bytes(&mut source,cx)?;}else{png.step(&mut owned,cx)?;}Ok(())}).unwrap();}
   assert!(png.started());assert!(source.is_empty()&&owned.is_none());assert_eq!(png.job.as_ref().unwrap().source().as_ptr(),pointer);
   for _ in 0..200000 {if png.failure.is_some(){break}caller.work_turn(grant,4096,|cx|{let result=if borrowed{png.advance_started_decoder(cx)}else{png.step(&mut owned,cx)};if result.is_err(){assert!(matches!(png.failure.as_ref(),Some(PngDecodeError::Animated)));}Ok(())}).unwrap();}
   assert!(matches!(png.failure.as_ref(),Some(PngDecodeError::Animated)));assert!(!png.ready()&&png.image.is_none()&&png.metadata.is_none());
   let mut builder=RasterCandidateBuilder::default();let mut candidate=None;caller.work_turn(grant,4096,|cx|{assert!(!builder.step(&mut png,&mut candidate,cx)?);Ok(())}).unwrap();assert!(candidate.is_none()&&builder.empty());
   caller.work_turn(grant,0,|cx|{let demand=png.close_demands(cx.retained_grant().maximum_copy_bytes)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|png.close_step(effect.grant().maximum_copy_bytes,effect))?;Ok(())}).unwrap();assert_eq!(png.job.as_ref().unwrap().source().as_ptr(),pointer);
   for _ in 0..100000 {if png.empty()&&png.construction.terminal_is_empty(){break}caller.work_turn(grant,4096,|cx|{if !png.construction.terminal_is_empty(){png.construction.close_step(cx)?;return Ok(())}let demand=png.close_demands(cx.retained_grant().maximum_copy_bytes)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|png.close_step(effect.grant().maximum_copy_bytes,effect))?;Ok(())}).unwrap();}
   assert!(png.empty()&&png.construction.terminal_is_empty());caller.finish();
  }
 }
`;
candidate.changed.set(ingress,original.replace(anchor,test+anchor));

if(process.argv.includes("--check")){console.log("staged ingress candidates",paths.map(p=>({path:p,sha256:sha(candidate.changed.get(p)!)})));process.exit(0)}
assert(process.argv.includes("--prepare"));await mkdir(stage);
for(const path of paths){const destination=resolve(stage,"tree",path),temporary=join(dirname(destination),".s");await mkdir(dirname(destination),{recursive:true});await writeFile(temporary,base.originals.get(path)!,{flag:"wx"});await rename(temporary,destination);assert.equal(sha(await readFile(destination,"utf8")),sha(base.originals.get(path)!));}
const child=Bun.spawn(["repo","land","checkout",stage,...paths],{env:{...Bun.env,SEMIO_LANGUAGE:"en"},stdin:"ignore",stdout:"inherit",stderr:"inherit"});assert.equal(await child.exited,0);
const manifest=await Bun.file(join(stage,"stage.json")).json();for(const path of paths){assert.equal(manifest.bases[path],sha(base.originals.get(path)!));assert.equal(sha(await readFile(join(stage,"base",manifest.bases[path]),"utf8")),manifest.bases[path]);const destination=resolve(stage,"tree",path);assert.equal(sha(await readFile(destination,"utf8")),manifest.bases[path]);const temporary=join(dirname(destination),".s");await writeFile(temporary,candidate.changed.get(path)!,{flag:"wx"});await rename(temporary,destination);assert.equal(sha(await readFile(destination,"utf8")),sha(candidate.changed.get(path)!));}
console.log("[PNG INGRESS STAGE] prepared",stage);
