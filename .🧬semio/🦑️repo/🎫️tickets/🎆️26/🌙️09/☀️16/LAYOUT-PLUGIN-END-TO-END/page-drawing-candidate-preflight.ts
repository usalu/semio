import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve, dirname } from "node:path";
import { createRustSourceAnalysisV1, readRustSourceClosureV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const repoRoot = resolve(process.argv[2] ?? process.cwd());
process.argv[2] = "--check";
const candidate = createRequire(import.meta.url)("./page-drawing-boundary-candidate.cjs");
const staged = new Map([...candidate.output].map(([p, content]) => [resolve(repoRoot, p), Buffer.from(content)]));
const rustRoot = resolve(repoRoot, candidate.root);
const page = staged.get(resolve(repoRoot, candidate.page)).toString();
const factory = staged.get(resolve(repoRoot, candidate.factory)).toString();
const toolchain = Bun.TOML.parse(await readFile(resolve(repoRoot,"rust-toolchain.toml"),"utf8")).toolchain.channel;
const cfgProcess = Bun.spawnSync(["rustup","run",toolchain,"rustc","--print","cfg","--target","wasm32-wasip2"]);
assert.equal(cfgProcess.exitCode,0,cfgProcess.stderr.toString());
const cfg = cfgProcess.stdout.toString().split("\n").filter(Boolean).map(value => value.replace(/=(".*")$/u, (_, q) => "=" + JSON.parse(q)));
const analysis = createRustSourceAnalysisV1();
const sourceRead = async p => {
  const virtual = staged.get(resolve(p));
  if (virtual) return virtual;
  try { return await readFile(p); } catch (e) { if (e.code === "ENOENT") return null; throw e; }
};
const manifestDirectory=dirname(resolve(repoRoot,candidate.manifest));
const closure=await readRustSourceClosureV1([rustRoot],repoRoot,cfg,sourceRead,{manifestDirectory,generated:()=>{}},analysis);
const bytes=closure.reduce((sum,f)=>sum+f.bytes,0);
assert.ok(closure.length<=32 && bytes<=262144);
console.log("candidate closure",JSON.stringify({files:closure.length,bytes,limitFiles:32,limitBytes:262144}));
for (const p of [candidate.root,candidate.page,candidate.dispatcher,candidate.factory]) {
  const source=staged.get(resolve(repoRoot,p));
  const result=Bun.spawnSync(["repo","tools","exec","--light","rustup","--","run",toolchain,"rustfmt","--edition","2021","--config","skip_children=true","--emit","stdout"],{stdin:source,stdout:"ignore",stderr:"pipe"});
  assert.equal(result.exitCode,0,p+"\n"+result.stderr.toString());
}
console.log("rustfmt parser: 4 staged Rust sources");
for (const token of ["StagedSourceAdmission::owned(OriginalPagePointer::take(command)", "StagedSourceAdmission::owned(std::mem::take(*payload))", "source.verify_original_read", "cancel_page_drawing_gesture", "take_current(input.operation.generation", "self.owners.step_original_birth"]) assert.ok(page.includes(token),token);
for (const token of ["PageDrawingCommand::Down(value)", "PageDrawingCommand::Move(value)", "PageDrawingCommand::Up(value)", "PageDrawingCommand::Patch(value)", "snapshot_read: &input.snapshot_read"]) assert.ok(factory.includes(token),token);
const fixturePaths=["🧵️retained-command-factories/🖼️page-drawing/gesture-admission.json","🧵️retained-command-factories/🖼️page-drawing/gesture-projection.json","🧵️retained-command-factories/🖼️page-drawing/gesture-rendered-world.json","🧪️tests/🔬️unit/page-drawing-gesture-emission.json","🧪️tests/🔬️unit/page-drawing-publication.json"];
const editor=dirname(dirname(dirname(resolve(repoRoot,candidate.page))));
for(const p of fixturePaths) assert.ok(JSON.parse(await readFile(resolve(editor,p),"utf8")));
const manifest=Bun.TOML.parse(staged.get(resolve(repoRoot,candidate.manifest)).toString());
assert.equal(manifest.package.name,"semio-s-artifact-layout-layout-page-drawing");
assert.ok(manifest.dependencies["semio-s-artifact-layout-layout-editor-commands"]);
console.log("ownership markers and 5 JSON fixtures checked");

const commandsEntry=resolve(editor,"🎮️commands/🦀️.rs");
const cmdFiles=await readRustSourceClosureV1([commandsEntry],repoRoot,cfg,sourceRead,{manifestDirectory:resolve(editor,"🎮️commands/📦️packages/🦀️rust"),generated:()=>{}},createRustSourceAnalysisV1());
const cmdBytes=cmdFiles.reduce((sum,f)=>sum+f.bytes,0);
console.log("commands closure and rejected co-location estimate",JSON.stringify({currentFiles:cmdFiles.length,currentBytes:cmdBytes,withPageFiles:cmdFiles.length+2,withPageBytes:cmdBytes+Buffer.byteLength(page)+staged.get(resolve(repoRoot,candidate.dispatcher)).length,limitFiles:32,limitBytes:262144}));
assert.ok(cmdFiles.length+2>32,"co-location must exceed file cap");

const editorFiles=await readRustSourceClosureV1([resolve(editor,"🦀️.rs")],repoRoot,cfg,sourceRead,{manifestDirectory:resolve(editor,"📦️packages/🦀️rust"),generated:()=>{}},createRustSourceAnalysisV1());
console.log("staged Editor closure",JSON.stringify({files:editorFiles.length,bytes:editorFiles.reduce((sum,f)=>sum+f.bytes,0),limitFiles:32,limitBytes:262144}));
