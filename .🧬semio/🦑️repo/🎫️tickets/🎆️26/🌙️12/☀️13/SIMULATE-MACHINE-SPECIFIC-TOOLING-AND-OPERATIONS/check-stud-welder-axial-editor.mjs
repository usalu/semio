import assert from "node:assert/strict";
const {plannedEdits:base}=await import(Bun.argv.includes("--with-stud-archive")?"./compose-stud-welder-archive.mjs":"./compose-stud-welder-axial-schema.mjs");const prefix=new Map(base.map(([p,,a])=>[p,a]));globalThis.studWelderPrefix=prefix;const touched=new Set();
for(const name of ["stage-stud-welder-axial-presentation.mjs","stage-stud-welder-axial-editor.mjs","stage-stud-welder-axial-interaction.mjs","stage-stud-welder-axial-editor-preview.mjs","stage-stud-welder-axial-mounted-law.mjs","stage-stud-welder-axial-text-test.mjs"]){
 const {plannedEdits}=await import("./"+name);for(const [p,b,a] of plannedEdits){const current=prefix.get(p)??await Bun.file(p).text();assert.equal(current,b,name+" "+p);prefix.set(p,a);touched.add(p)}
}
if(Bun.argv.includes("--with-manifest")){globalThis.process3dAppManifestPrefix=prefix;const {plannedEdits}=await import("./stage-process3d-app-manifest-owner.mjs");for(const [p,b,a] of plannedEdits){const current=prefix.has(p)?prefix.get(p):await Bun.file(p).text().catch(()=>null);assert.deepEqual(current,b,p);prefix.set(p,a);touched.add(p)}}
for(const p of touched){if(!p.endsWith(".rs"))continue;const r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(prefix.get(p)),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,p+" "+r.stderr.toString())}
export {prefix};console.log("Stud Welder editor and mounted law compose and parse across "+touched.size+" paths.");
