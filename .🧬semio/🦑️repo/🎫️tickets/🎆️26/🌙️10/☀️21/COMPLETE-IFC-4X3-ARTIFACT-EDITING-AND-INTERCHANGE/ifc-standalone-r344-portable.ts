/** 📦 Composes bounded large IFC4 wall editing over the installed R343 proof. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync, readFileSync} from "node:fs";
import {dirname, relative, resolve} from "node:path";
import {app, prototype} from "./ifc4-rail-depth-client-candidate.ts";
import {railOwnerPath, railWorkerPath} from "./ifc4-rail-depth-transport.ts";
import {wallQuantityProofPath} from "./ifc4-rail-proof-passes.ts";
import {narrowLargeRailUpdates} from "./ifc4-rail-large-narrow-transform.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const digest=(bytes:string|Buffer)=>createHash("sha256").update(bytes).digest("hex");
const preimages=new Map([
  [railOwnerPath,"62a31807d6d17a09111e2b3689e7581b274964c30d1d1b886bf5ce3a0ad3487b"],
  [wallQuantityProofPath,"5499d2c39d6b258a90dfdab0eb0017931ef189f8cd4d964d61c6be72c6de96cb"],
]);
const base=new Map<string,string>();
for(const [file,pin] of preimages){
  const text=readFileSync(file,"utf8");
  assert.equal(digest(text),pin,file);
  base.set(file,text);
}
assert.equal(digest(readFileSync(resolve(import.meta.dirname,"ifc4-rail-large-narrow-transform.ts"))),
  "02ed15b0747ab66e8d81955788aa605dabe05a8bbcf18b11767481f5b0c3a3e0");

export const updates=narrowLargeRailUpdates(base);
const scan=resolve(dirname(railOwnerPath),"wall-large-source.ts");
const scanner=updates.get(scan)!;
const limitExport="export const maxWallQuantitySourceBytes=2*1024*1024;\nexport const maxWallQuantitySourceRecords=32_768;\n";
const entry=scanner.indexOf("type Control=");
assert.ok(entry>0);
updates.set(scan,scanner.slice(0,entry)+limitExport+scanner.slice(entry)
  .replaceAll("2097152","maxWallQuantitySourceBytes").replaceAll("32768","maxWallQuantitySourceRecords"));

const prior=updates.get(wallQuantityProofPath)!;
const planner=prior.replace('import {scanLargeRailSource} from "./wall-large-source.ts";',
  'import {maxWallQuantitySourceBytes,maxWallQuantitySourceRecords,scanLargeRailSource} from "./wall-large-source.ts";')
  .replace(/^import \{(?:IfcStepReader|prepareIfcStepSource)\}[^\n]*\n/gmu,"")
  .replace("async function prove(source:string,product:bigint","async function prove(product:bigint")
  .replace("proof=await prove(source,product,control","proof=await prove(product,control")
  .replaceAll("2097152","maxWallQuantitySourceBytes").replaceAll("32768","maxWallQuantitySourceRecords");
assert.notEqual(planner,prior);
updates.set(wallQuantityProofPath,planner);

const owner=updates.get(railOwnerPath)!;
assert.equal(owner.split("this.#source.length<=2097152").length,2);
updates.set(railOwnerPath,'import {maxWallQuantitySourceBytes} from "./wall-large-source.ts";\n'+
  owner.replace("this.#source.length<=2097152","this.#source.length<=maxWallQuantitySourceBytes"));

export {railWorkerPath};
export const plan=[...updates].map(([file,text])=>({
  file:relative(process.cwd(),file),before:existsSync(file)?digest(readFileSync(file)):null,
  after:digest(text),bytes:Buffer.byteLength(text),
}));
if(import.meta.main)await standaloneReleaseCommand({
  app,html:resolve(prototype,"index.html"),build:resolve(prototype,"build.ts"),
  scope:"ifc-standalone-bounded-large-wall",updates,plan,planFile:"ifc-standalone-r344-plan.json",
});
