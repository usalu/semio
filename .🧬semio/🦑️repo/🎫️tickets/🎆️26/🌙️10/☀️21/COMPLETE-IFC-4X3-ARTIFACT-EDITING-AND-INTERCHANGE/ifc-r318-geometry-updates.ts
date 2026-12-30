/** 🧱 Composes source-owned clean draft preview and bounded AdvancedBrep observations. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {advancedBoundaryApp,advancedBoundaryGeometryUpdates} from "./ifc-advanced-boundary-overlay.ts";

const digest=(bytes:string|Buffer)=>createHash("sha256").update(bytes).digest("hex");
assert.equal(digest(readFileSync(new URL("./ifc-advanced-boundary-overlay.ts",import.meta.url))),"02c9be09ad9e99e7f76dbf032ac288edcabd122a378cec4f20fca4bac54e9d54");
assert.equal(digest(readFileSync(new URL("./ifc-advanced-boundary-plan.json",import.meta.url))),"37c75d3878c308cdac158312a0317f15116b1ded708451610514571daa07251c");
export const app=join(root,"🧪️prototype/app.ts");

/** 📄 Retains the ordinary original-source path for a draft without replay commands. */
export function cleanDraftWorkerApp(source:string){
  const guard="    const prepared=draft?undefined:await readIfc4x3WorkerPreview(text,{";
  assert.equal(source.split(guard).length,2);
  return source.replace(guard,"    const prepared=draft?.commands.length?undefined:await readIfc4x3WorkerPreview(text,{");
}

export function r318GeometryUpdates(appBase:string){
  assert.equal(digest(appBase),"e2e5f0e895511b154c14ea9c85a8b32dcdb50440b808f93a624ba7ed1c744385");
  const updates=advancedBoundaryGeometryUpdates();
  assert.equal(updates.has(app),false);
  updates.set(app,cleanDraftWorkerApp(advancedBoundaryApp(appBase)));
  const plan=Array.from(updates,([file,after])=>({
    file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),
    before:file===app?digest(appBase):existsSync(file)?digest(readFileSync(file)):null,
    after:digest(after),bytes:Buffer.byteLength(after),
  }));
  return {updates,plan};
}
