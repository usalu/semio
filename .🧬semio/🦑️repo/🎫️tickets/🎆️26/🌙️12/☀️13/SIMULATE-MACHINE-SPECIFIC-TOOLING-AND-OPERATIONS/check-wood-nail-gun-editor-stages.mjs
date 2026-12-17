import assert from "node:assert/strict";
globalThis.woodNailGunPrefix=new Map();
for(const name of ["stage-wood-nail-gun-direct.mjs","stage-wood-nail-gun-world.mjs","stage-wood-nail-gun-preview.mjs"]){
 const {plannedEdits}=await import("./"+name);
 for(const [path,before,after] of plannedEdits){const current=globalThis.woodNailGunPrefix.get(path)??await Bun.file(path).text();assert.equal(current,before,path);globalThis.woodNailGunPrefix.set(path,after)}
}
for(const [path,source] of globalThis.woodNailGunPrefix) {
 const result=Bun.spawnSync(["/Users/ueleli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt".replace("/uel eli/","/ueli/").replace("/uel eli/","/ueli/").replace("/ueleli/","/ueli/"),"--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(source),stdout:"ignore",stderr:"pipe"});
 assert.equal(result.exitCode,0,path+" "+result.stderr.toString());
}
console.log("Nail editor stages compose and parse: "+globalThis.woodNailGunPrefix.size+" paths.");
