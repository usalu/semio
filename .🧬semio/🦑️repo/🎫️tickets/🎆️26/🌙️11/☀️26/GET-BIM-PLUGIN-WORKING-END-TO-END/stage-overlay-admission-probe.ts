import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { plugin } from "bun";

const stageModule = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run";
const relative = stageModule + "/🟦️.ts";
const live = resolve(relative);
const mode = process.env.SEMIO_STAGE_ADMISSION_PROBE;
assert.ok(mode === "red" || mode === "green");
const revision = mode === "red" ? "xf" : "xv";
const source = readFileSync(join(import.meta.dir, "🗑️generated", revision, "tree", relative), "utf8");
assert.equal(createHash("sha256").update(source).digest("hex"), mode === "red"
  ? "18946649f4ef27e2df7cf6b07ded5262b3d1a5e1a09f6069b4ee5de5a8d764bd"
  : "07956c7ba160caa7fc17c784bd8e2df18ff19d81abcb06dd49b11fb8b9ab0293");
plugin({ name: "exact-stage-admission", setup(builder) {
  builder.onLoad({filter: /stage-run[\\/]🟦️\.ts$/u}, ({path}) => path === live ? {contents: source, loader: "ts"} : undefined);
}});
const { STAGE_RUN_PROTOCOL_V1, withStageOverlayV1 } = await import(pathToFileURL(live).href);

const temporary = mkdtempSync(join(import.meta.dir, "🗑️generated", "xv-check-"));
const put = (root: string, file: string, body: string) => {
  const resolved = join(root, file);
  mkdirSync(dirname(resolved), {recursive: true});
  writeFileSync(resolved, body);
};
try {
  const workspace = join(temporary, "live"), stage = join(temporary, "stage");
  put(workspace, "✏️s/a.txt", "live");
  put(stage, "tree/✏️s/b.txt", "staged");
  put(stage, "stage.json", JSON.stringify({version:1,id:"stage",lane:"T",title:"Test",bases:{"✏️s/b.txt":null},deletes:[]}));
  const request = {root:workspace,directory:stage,files:[],language:"en",environment:{}};
  const calls: string[] = [];
  const common = {rule:{...STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:512},journal:null,overlayBase:join(temporary,"base")};
  const ports = {...common,admitAssembly:async()=>{calls.push("admit");return async()=>{calls.push("release");};}};
  const failure = Error("guarded stage fixture");
  let admit;
  const admission = new Promise(resolve => { admit = resolve; });
  let entered;
  const enteredAdmission = new Promise(resolve => { entered = resolve; });
  const consume = async (overlay: string) => {
    assert.equal(readFileSync(join(overlay,"✏️s/b.txt"),"utf8"),"staged");
    calls.push("consumer");
  };
  if (mode === "red") {
    await withStageOverlayV1(request,{...ports,build:async()=>{calls.push("assemble");}},consume);
  } else {
    const run = withStageOverlayV1(request,{
      ...common,
      admitAssembly:async()=>{calls.push("admit");entered();await admission;return async()=>{calls.push("release");};},
      build:async()=>{calls.push("assemble");},
    },consume);
    await enteredAdmission;
    assert.deepEqual(calls,["admit"]);
    admit();
    await run;
  }
  assert.deepEqual(calls,["admit","assemble","release","consumer"]);
  const success = [...calls];
  calls.length=0;
  await assert.rejects(withStageOverlayV1(request,{...ports,build:async()=>{calls.push("assemble");throw failure;}},consume),error=>error===failure);
  assert.deepEqual(calls,["admit","assemble","release"]);
  const failurePath = [...calls];
  calls.length=0;
  await assert.rejects(withStageOverlayV1(request,{...common,admitAssembly:async()=>{calls.push("refused");throw failure;},build:async()=>{calls.push("assemble");}},consume),error=>error===failure);
  assert.deepEqual(calls,["refused"]);
  console.log(JSON.stringify({success,failure:failurePath,refused:calls}));
} finally {
  rmSync(temporary,{recursive:true,force:true});
}
