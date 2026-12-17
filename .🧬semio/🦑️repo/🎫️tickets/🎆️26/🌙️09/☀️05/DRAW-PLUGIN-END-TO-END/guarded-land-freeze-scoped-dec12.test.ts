import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
const root = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts");
const script = fileURLToPath(new URL("./stage-land-generation-dec12.py", import.meta.url));
const generate = flag => { const run = spawnSync("repo", ["tools", "exec", "--light", "python", "--", script, root, flag], { encoding:"utf8" }); if (run.status) throw Error(run.stderr); return run.stdout; };
const schema = generate("--schema"), source = generate("--source");
const checkout = resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"), staged = process.env.DRAW_CHECKOUT_CAPTURE_STAGE!;
Bun.plugin({name:"freeze-land", setup(build) {
  build.onLoad({filter:/🚉️land[\\/]🟦️\.ts$/u}, ({path}) => path === root ? {contents:source.replace('import schema from "./🧬️schema/🔣️.json" with {type:"json"};', "const schema = " + schema + ";"), loader:"ts"} : undefined);
  build.onLoad({filter:/📸️checkout-snapshot[\\/]🟦️\.ts$/u}, () => ({contents:readFileSync(staged,"utf8"),loader:"ts"}));
  build.onLoad({filter:/📸️checkout-snapshot[\\/]📦️row-table[\\/]🟦️\.ts$/u}, () => ({contents:readFileSync(staged.replace("guarded-checkout-","guarded-rows-"),"utf8"),loader:"ts"}));
}});
const land = await import(root), capture = await import(checkout);
const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));

test("cooperative generation freeze excludes mutators and supplies stable captured bytes", async () => {
 const folder=mkdtempSync(join(generated,"freeze-")), workspace=join(folder,"w"), stage=join(folder,"l");
 try {
  mkdirSync(join(workspace,"art"),{recursive:true}); writeFileSync(join(workspace,"art/doc"),"base");
  land.landCheckoutV1(workspace,stage,["art/doc"],{lane:"test",title:"Freeze Stage"},workspace);
  land.withLandStageWriterV1(stage,()=>writeFileSync(join(stage,"tree/art/doc"),"frozen"));
  land.withLandStageWriterV1(stage,()=>{
   expect(()=>land.landStageGenerationV1(workspace,stage,undefined)).toThrow("busy");
   expect(()=>land.landDeleteV1(workspace,stage,["art/doc"],workspace)).toThrow("busy");
  });
  const generation=land.landStageGenerationV1(workspace,stage,undefined);
  const edits=generation.edits.map(edit=>({path:edit.path,base:edit.base,change:edit.after===null?{kind:"delete"}:{kind:"write",contents:Uint8Array.from(edit.bytes),sha256:edit.after,executable:edit.executable}}));
  const request={workspace,state:join(folder,"m"),environment:{SEMIO_LAND_CACHE:join(folder,"s")},entries:["art"],retention:{minimumFreeBytes:0},observation:{settleMilliseconds:0}};
  const stop=new AbortController();stop.abort(new Error("cancel before capture"));
  await expect(capture.withGuardedCheckoutSnapshotV1({...request,signal:stop.signal},edits,async()=>{})).rejects.toThrow("cancel before capture");
  land.withLandStageWriterV1(stage,()=>writeFileSync(join(stage,"tree/art/doc"),"later"));
  expect(()=>land.landStageGenerationV1(workspace,stage,generation.digest)).toThrow("pinned digest");
  await capture.withGuardedCheckoutSnapshotV1(request,edits,async result=>{
   expect(readFileSync(join(result.snapshot.root,"art/doc"),"utf8")).toBe("frozen");
   expect(readFileSync(join(workspace,"art/doc"),"utf8")).toBe("base");
  });
 } finally {rmSync(folder,{recursive:true,force:true});}
},30000);
