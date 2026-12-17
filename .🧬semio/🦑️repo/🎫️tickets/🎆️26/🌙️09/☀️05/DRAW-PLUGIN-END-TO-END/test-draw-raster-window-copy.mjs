import assert from "node:assert/strict";
import { dirname, join, resolve } from "node:path";
import { blake3 } from "@noble/hashes/blake3.js";
const [overlayPath,fixturePath,work] = Bun.argv.slice(2);
const overlay=await Bun.file(overlayPath).json();
const raster=Object.entries(overlay).find(([path])=>path.endsWith("🏗️raster-rebuild/🦀️.rs"))?.[1];
assert.ok(raster,"exact rebuild source missing");
const singleSample = process.env.DRAW_RASTER_SINGLE_SAMPLE === "1";
const implementation = singleSample ? raster.replace(".min(WINDOW_SAMPLES)",".min(1)") : raster;
assert.equal(singleSample,implementation!==raster);
const reference = resolve("✏️s","🔌️plugins","🖍️draw","🗿️artifacts","🖍️drawing","🏅️standards","🔖️1","🪆️subsets","✳️any","🧬️schema","🖼️raster-blob","🦀️.rs");
const fixture = await Bun.file(fixturePath).json();
const native = await Bun.file(new URL("./draw-raster-window-copy-native.rs",import.meta.url)).text();
const source = [
  "#[path = "+JSON.stringify(reference)+"] mod reference;",
  "mod rebuild {",implementation,"}",
  "const RGBA:[usize;4]="+JSON.stringify(fixture.rgba)+";",
  "const STRIDE:[usize;4]="+JSON.stringify(fixture.stride)+";",
  "const CASES:[(u32,u32,usize);"+fixture.cases.length+"]=["+fixture.cases.map(row=>"("+[row.width,row.height,row.items]+")")+"];",
  native,
].join("\n");
const lane=resolve(".cache/b/r/m/u/l/pf4b90");
const paths=new Set();
const artifacts=new Map();
for await (const path of new Bun.Glob("**/*.{rlib,rmeta,dylib}").scan({cwd:lane,absolute:true})){
  paths.add(dirname(path));
  artifacts.set(path.split("/").at(-1),path);
}
const dependencies={
  semio_framework_value:"8521061f396ea96a",
  semio_framework_job:"0e179a6c0c01debf",
  semio_framework_hash:"47ee9631cd85838c",
};
const args=Object.entries(dependencies).flatMap(([name, hash])=>{
  const prefix="lib"+name+"-"+hash;
  const meta=artifacts.get(prefix+".rmeta"), lib=artifacts.get(prefix+".rlib");
  assert.ok(meta && lib, "missing warmed "+name);
  return ["--extern",name+"="+meta,"--extern",name+"="+lib];
});
const rust=Bun.spawnSync(["rustup","which","--toolchain","nightly-2026-07-20","rustc"]);
assert.equal(rust.exitCode,0,rust.stderr.toString());
const output=join(work,"draw-raster-window-copy-test");
const compile=Bun.spawn([rust.stdout.toString().trim(),"--edition=2021","-O","-","-o",output,...args,...[...paths].flatMap(dir=>["-L","dependency="+dir])],{stdin:"pipe",stdout:"inherit",stderr:"inherit"});
compile.stdin.write(source);
compile.stdin.end();
assert.equal(await compile.exited,0);
const run=Bun.spawnSync([output]);
assert.equal(run.exitCode,0,run.stderr.toString());
const rows=run.stdout.toString().trim().split("\n");
assert.equal(rows.length,fixture.cases.length);
for (const [index,row] of rows.entries()) {
  const [width,height,items,turns,windows,largest,elapsed,digest]=row.split(" ");
  const {width:w,height:h,items:grant}=fixture.cases[index];
  assert.deepEqual([+width,+height,+items],[w,h,grant]);
  const rgba=Buffer.alloc(w*h*4);
  for(let pixel=0;pixel<w*h;pixel++) for(let channel=0;channel<4;channel++) rgba[pixel*4+channel]=(fixture.rgba[channel]+pixel*fixture.stride[channel])&255;
  assert.equal(digest,Buffer.from(blake3(rgba)).toString("hex"));
  assert(+largest<=Math.min(grant,1024));
  if(singleSample || grant===1) assert.equal(+windows,w*h);
  else assert(+windows<w*h/500);
  console.log(JSON.stringify({width:w,height:h,items:grant,singleSample,turns:+turns,windows:+windows,largest:+largest,elapsedUs:+elapsed,digest}));
}
