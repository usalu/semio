import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {join,resolve} from "node:path";
const require=createRequire(resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs"));
const sharp=require("sharp");
const d=import.meta.dir,out=join(d,"🗑️generated","performance-dec10");
const fixture=await Bun.file(join(d,"image-signature-cases.json")).json();
const input=sharp({create:{width:8,height:8,channels:3,background:"#16d3a7"}});
const [png,jpeg]=await Promise.all([input.clone().png().toBuffer(),input.clone().jpeg().toBuffer()]);
const actual={png,jpeg,truncated:png.subarray(0,7),empty:Buffer.alloc(0)};
for (const format of ["png", "jpeg"]) {
 const decoded = await sharp(actual[format]).metadata();
 assert.equal(decoded.format, format);
 assert.equal(decoded.width, 8);
 assert.equal(decoded.height, 8);
}
for (const bytes of [actual.truncated, actual.empty]) await assert.rejects(async () => sharp(bytes).metadata());
const body=await Bun.file(join(d,"draw-reserved-image-candidate.rs")).text();
const start=body.indexOf("#[derive(Clone, Copy, PartialEq, Eq, Debug)]");
const finish=body.indexOf("type App=EditorApp",start);
assert(start>=0&&finish>start);
const cases=fixture.formats.map(({bytes,media,expected})=>"assert_eq!(picker_raster_format(&["+[...actual[bytes].subarray(0,8)].join(",")+"], "+JSON.stringify(media)+"), "+(expected===null?"None":"Some(PickerRasterFormat::"+expected+")")+");");
const path=join(out,"image-signature-probe.rs"), binary=join(out,"image-signature-probe");
await Bun.write(path,body.slice(start,finish)+"fn main(){\n"+cases.join("\n")+"\n}");
const rustc=".cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc";
for(const cmd of [[rustc,"--edition","2024","--crate-name","draw_image_signature",path,"-o",binary],[binary]]){
 const run=Bun.spawnSync(cmd,{stdout:"inherit",stderr:"inherit"});assert.equal(run.exitCode,0);
}
console.log("Passed "+cases.length+" signature cases against independent Sharp fixtures");
