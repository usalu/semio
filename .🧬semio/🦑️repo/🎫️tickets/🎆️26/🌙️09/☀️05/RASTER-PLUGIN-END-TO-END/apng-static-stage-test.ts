import assert from "node:assert/strict";
import {mkdir,readFile,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {build,png,sha} from "./apng-static-policy-bundle.ts";
import {apng} from "./apng-two-frame.ts";
const root=import.meta.dir,stage=join(root,"🗑️generated","pn"),testPath="🧰️framework/🔨️modules/🔲️pixels/📷️png/📥️decode/🧪️tests/🦀️.rs";
const original=await readFile(testPath,"utf8");assert.equal(sha(original),"25618f80d978c83bbb1ac031961fae1e9d7e75d1e10fe7a8ed58eb2b46e21f99");const {originals,changed}=await build();
const at=apng.indexOf(Buffer.from("acTL"));assert.equal(at,37);const corrupt=Buffer.from(apng);corrupt[at+4]^=1;
const preheader=Buffer.concat([apng.subarray(0,8),apng.subarray(33,53),apng.subarray(8,33),apng.subarray(53)]);
const bytes=(buffer:Uint8Array)=>[...buffer].join(",");
const body=`\n#[test] fn png_animation_policy_preserves_generic_and_rejects_raster_after_crc(){\n let data=vec![${bytes(apng)}];\n let apng_input=||PngDecodeInput{data:data.clone(),max_pixels:100,max_bytes:65536,max_chunks:64};\n let expected=oracle(&data);let mut generic=PngDecodeJob::new(apng_input()).unwrap();finish(&mut generic,4096).unwrap();assert_eq!(generic.result().unwrap().pixels,expected.pixels);drain(generic);\n let mut strict=PngDecodeJob::new_with_policy(apng_input(),PngAnimationPolicy::RequireStatic).unwrap();assert_eq!(finish(&mut strict,4096),Err(PngDecodeError::Animated));drain(strict);\n let mut broken=PngDecodeJob::new_with_policy(PngDecodeInput{data:vec![${bytes(corrupt)}],max_pixels:100,max_bytes:65536,max_chunks:64},PngAnimationPolicy::RequireStatic).unwrap();assert_eq!(finish(&mut broken,4096),Err(PngDecodeError::Invalid("PNG CRC mismatch")));drain(broken);\n let mut early=PngDecodeJob::new_with_policy(PngDecodeInput{data:vec![${bytes(preheader)}],max_pixels:100,max_bytes:65536,max_chunks:64},PngAnimationPolicy::RequireStatic).unwrap();assert_eq!(finish(&mut early,4096),Err(PngDecodeError::Invalid("IHDR must be first")));drain(early);\n let still=input(&rows()[0]["input"]);let mut static_png=PngDecodeJob::new_with_policy(still,PngAnimationPolicy::RequireStatic).unwrap();finish(&mut static_png,4096).unwrap();drain(static_png);\n}\n`;
assert(!original.includes("png_animation_policy_preserves_generic_and_rejects_raster_after_crc"));
const rows=new Map([[png,changed.get(png)!],[testPath,original+body]]);for(const [path] of rows)assert(resolve(stage,"tree",path).length+15<=256,"stage path too long");
console.log("staged inputs",[...rows].map(([p,s])=>({path:p,sha256:sha(s)})));if(process.argv.includes("--check"))process.exit(0);
assert(process.argv.includes("--prepare"));await mkdir(stage);const checkout=Bun.spawn(["repo","land","checkout",stage,...rows.keys()],{env:{...Bun.env,SEMIO_LANGUAGE:"en"},stdin:"ignore",stdout:"inherit",stderr:"inherit"});assert.equal(await checkout.exited,0);
for(const [path,content] of rows){const dst=join(stage,"tree",path);const source=path===png?originals.get(path)!:original;assert.equal(sha(await readFile(dst,"utf8")),sha(source));await writeFile(dst,content);assert.equal(sha(await readFile(dst,"utf8")),sha(content))}
console.log("[APNG STAGE] prepared",stage);
