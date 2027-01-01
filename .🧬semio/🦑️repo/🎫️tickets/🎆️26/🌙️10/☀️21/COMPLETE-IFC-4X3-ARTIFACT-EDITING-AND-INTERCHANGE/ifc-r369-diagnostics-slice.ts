/** 🔍 Requalifies the complete R369 diagnostics slice with the corrected transform fixture. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync} from "node:fs";
import {readFile} from "node:fs/promises";
import {basename,dirname,relative,resolve,sep} from "node:path";
import ts from "typescript";
import {r369BrowserFingerprint,r369BrowserSlices} from "./ifc-r369-browser-sweep.ts";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";

const baseline="64b887563fedc189e73e97cb75efdd4d7f044bab68f94c53fb7083fe533345de";
const pin="8b3ae78d4953dd5db45c30b3dbb63dde03b94cb3a89ca131b907ed0b4b7890d8";
const root=import.meta.dirname,workspace=resolve("."),candidate=resolve(root,"🗑️generated/r369-a");
const original=resolve(root,"ifc-diagnostics-browser.test.ts"),replacement=resolve(root,"ifc-r369-diagnostics-browser.test.ts");
assert.equal(r369BrowserSlices[0]!.filter(file=>file===original).length,1);
export const r369DiagnosticsSlice=r369BrowserSlices[0]!.map(file=>file===original?replacement:file);

const resolveLocal=(from:string,ref:string)=>{
 const path=resolve(dirname(from),ref);
 const result=[path,path+".ts",path+".tsx",path+".json",path+".mjs",path.replace(/[.]js$/u,".ts")].find(candidate=>existsSync(candidate));
 assert.ok(result,ref);return result;
};

/** 🧾 Binds the exact unchanged sweep and full selected replacement slice. */
export async function r369DiagnosticsFingerprint(){
 assert.equal(await r369BrowserFingerprint(),baseline);
 const hash=createHash("sha256").update(baseline).update(JSON.stringify(r369DiagnosticsSlice.map(file=>basename(file))));
 const pending=[import.meta.path,replacement],seen=new Set<string>();
 for(const file of pending){
  if(seen.has(file))continue;
  assert.ok(file.startsWith(workspace+sep),file);seen.add(file);
  const bytes=await readFile(file);
  hash.update(JSON.stringify(relative(workspace,file).split(sep).join("/"))).update(createHash("sha256").update(bytes).digest());
  if(file===import.meta.path||!/[.](?:ts|tsx|mjs|js)$/u.test(file))continue;
  for(const entry of ts.preProcessFile(bytes.toString("utf8"),true,true).importedFiles)
   if(entry.fileName.startsWith("."))pending.push(resolveLocal(file,entry.fileName));
 }
 return hash.digest("hex");
}

if(import.meta.main){
 const [argument]=Bun.argv.slice(2),caseManifest=await r369DiagnosticsFingerprint();
 if(argument==="--fingerprint") console.log(JSON.stringify({caseManifest,files:r369DiagnosticsSlice.length}));
 else{
  assert.equal(argument,caseManifest);
  assert.equal((await inspectStandaloneIfcPages(candidate)).sha256,pin);
  const run=Bun.spawn(["repo","tools","exec","--light","bun","--","test",...r369DiagnosticsSlice],{
   env:{...process.env,IFC_POC_TEST_DIR:candidate,IFC_POC_TEST_MANIFEST:pin},
   stdin:"inherit",stdout:"inherit",stderr:"inherit",
  });
  const exit=await run.exited;
  assert.equal((await inspectStandaloneIfcPages(candidate)).sha256,pin);
  assert.equal(await r369DiagnosticsFingerprint(),caseManifest);
  console.log(JSON.stringify({slice:"0/16",candidate,manifestSha256:pin,caseManifest,cases:r369DiagnosticsSlice.map(file=>basename(file)),exit}));
  process.exitCode=exit===0?0:1;
 }
}
