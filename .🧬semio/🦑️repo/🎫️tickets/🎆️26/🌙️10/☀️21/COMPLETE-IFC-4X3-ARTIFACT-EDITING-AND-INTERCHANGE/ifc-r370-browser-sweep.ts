/** 🧪 Independent R370 regression roster over frozen R369 with signed texture coverage. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync} from "node:fs";
import {readFile} from "node:fs/promises";
import {basename,dirname,relative,resolve,sep} from "node:path";
import ts from "typescript";
import {r369BrowserFingerprint,r369BrowserSlices} from "./ifc-r369-browser-sweep";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site";
const root=import.meta.dirname,workspace=resolve("."),prior="64b887563fedc189e73e97cb75efdd4d7f044bab68f94c53fb7083fe533345de",pin="8a337375adb78fc2734d38d20a9ae6bf6e262454f2f0f6905248c9354c45b62a";
const normal=resolve(root,"🗑️generated/r370-a"),auth=resolve(root,"🗑️generated/r370-auth"),binding=resolve(root,"ifc-r370-test-binding.ts");
const replaced=resolve(root,"ifc-diagnostics-browser.test.ts"),correction=resolve(root,"ifc-r369-diagnostics-browser.test.ts"),signedBrowser=resolve(root,"ifc-texture-signed-browser.test.ts"),signedUnit=resolve(root,"ifc-texture-signed.test.ts");
assert.equal(r369BrowserSlices.flat().filter(file=>file===replaced).length,1);
export const r370BrowserSlices=[...r369BrowserSlices.map(files=>files.map(file=>file===replaced?correction:file)),[signedBrowser],[signedUnit]];
export const r370BrowserFiles=r370BrowserSlices.flat();
assert.equal(r370BrowserSlices.length,18);assert.equal(r370BrowserFiles.length,408);assert.equal(new Set(r370BrowserFiles).size,408);
const resolveLocal=(from:string,ref:string)=>{const path=resolve(dirname(from),ref),choices=[path,path+".ts",path+".tsx",path+".json",path+".mjs",path.replace(/[.]js$/u,".ts")];const found=choices.find(candidate=>existsSync(candidate));assert.ok(found,"Missing "+ref+" from "+from);return found};
/** 🧾 Binds prior corpus and local corrected/signed dependency closure. */
export async function r370BrowserFingerprint():Promise<string>{
 assert.equal(await r369BrowserFingerprint(),prior);
 const hash=createHash("sha256").update(prior).update(JSON.stringify(r370BrowserSlices.map(files=>files.map(file=>basename(file)))));
 const pending=[correction,signedBrowser,signedUnit,binding,resolve(root,"ifc-r370-predecessor.json"),import.meta.path],seen=new Set<string>();
 for(const file of pending){if(seen.has(file))continue;assert.ok(file.startsWith(workspace+sep),file);seen.add(file);const bytes=await readFile(file);hash.update(JSON.stringify(relative(workspace,file).split(sep).join("/"))).update(createHash("sha256").update(bytes).digest());if(file===import.meta.path||!/[.](?:ts|tsx|mjs|js)$/u.test(file))continue;for(const entry of ts.preProcessFile(bytes.toString("utf8"),true,true).importedFiles)if(entry.fileName.startsWith("."))pending.push(resolveLocal(file,entry.fileName))}
 return hash.digest("hex");
}
if(import.meta.main){
 const [candidateArgument,authArgument,expected,expectedCases]=Bun.argv.slice(2);
 if(candidateArgument==="--fingerprint")console.log(JSON.stringify({cases:r370BrowserFiles.length,slices:r370BrowserSlices.length,caseManifest:await r370BrowserFingerprint()}));
 else{
  assert.equal(resolve(candidateArgument??""),normal);assert.equal(resolve(authArgument??""),auth);assert.equal(expected,pin);assert.match(expectedCases??"",/^[0-9a-f]{64}$/u);
  const caseManifest=await r370BrowserFingerprint();assert.equal(caseManifest,expectedCases);
  const verify=async()=>{assert.equal((await inspectStandaloneIfcPages(normal)).sha256,pin);assert.equal((await readPinnedStandaloneIfcSite(auth,pin)).size,10);assert.equal(await r370BrowserFingerprint(),caseManifest)};
  await verify();const outcomes:number[]=[];
  for(const [index,files] of r370BrowserSlices.entries()){
   await verify();const site=index===15||index===16?auth:normal;
   const args=index<=14?["test","--preload",binding,...files]:["test",...files];
   const run=Bun.spawn(["repo","tools","exec","--light","bun","--",...args],{env:{...process.env,IFC_POC_TEST_DIR:site,IFC_POC_TEST_MANIFEST:pin},stdin:"inherit",stdout:"inherit",stderr:"inherit"});
   const exit=await run.exited;outcomes.push(exit);await verify();console.log(JSON.stringify({slice:index+"/18",candidate:site,manifestSha256:pin,caseManifest,cases:files.map(file=>basename(file)),exit}));if(exit===130||exit===137||exit===143)process.exit(exit);
  }
  console.log(JSON.stringify({candidate:normal,manifestSha256:pin,caseManifest,outcomes}));process.exitCode=outcomes.some(exit=>exit!==0)?1:0;
 }
}
