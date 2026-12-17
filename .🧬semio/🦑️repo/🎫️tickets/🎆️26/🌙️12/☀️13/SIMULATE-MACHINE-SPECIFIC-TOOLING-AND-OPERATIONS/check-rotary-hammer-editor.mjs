import assert from "node:assert/strict";
const prefix=new Map();globalThis.woodNailGunPrefix=prefix;
for(const name of ["stage-wood-nail-gun-direct.mjs","stage-wood-nail-gun-world.mjs","stage-wood-nail-gun-preview.mjs"]){const {plannedEdits}=await import("./"+name);for(const [p,b,a] of plannedEdits){assert.equal(prefix.get(p)??b,b,p);prefix.set(p,a)}}
globalThis.rotaryHammerPrefix=prefix;
for(const name of ["stage-rotary-hammer-editor.mjs","stage-rotary-hammer-actions.mjs","stage-rotary-hammer-interaction.mjs","stage-rotary-hammer-preview.mjs","stage-rotary-hammer-mounted-law.mjs"]){
 const {plannedEdits}=await import("./"+name);
 for(const [path,before,after] of plannedEdits){const current=prefix.get(path)??await Bun.file(path).text();assert.equal(current,before,path);prefix.set(path,after)}
}
for(const [path,source] of prefix){if(!path.includes("✏️editor/")||!path.endsWith(".rs"))continue;
 const r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(source),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,path+" "+r.stderr.toString());}
console.log("Rotary editor composes and parses over Nail.");

export {prefix};
