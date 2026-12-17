import assert from "node:assert/strict";
const {plannedEdits}=await import("./compose-wood-tenoner-centered-full.mjs");const prefix=new Map(plannedEdits.map(([p,,a])=>[p,a]));
if(Bun.argv.includes("--with-manifest")){globalThis.process3dAppManifestPrefix=prefix;const manifest=await import("./stage-process3d-app-manifest-owner.mjs");for(const [p,b,a] of manifest.plannedEdits){const current=prefix.has(p)?prefix.get(p):await Bun.file(p).text().catch(()=>null);assert.deepEqual(current,b,p);prefix.set(p,a)}}
for(const [p,s] of prefix){if(!p.endsWith(".rs"))continue;const r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(s),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,p+" "+r.stderr.toString())}
export {prefix};console.log("Full tenoner overlay Rust syntax parsed across all guarded source paths.");
