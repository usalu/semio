/** 🧪 Qualifies R369 against frozen R366 cases and two exact added journeys. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync} from "node:fs";
import {readFile} from "node:fs/promises";
import {basename,dirname,relative,resolve,sep} from "node:path";
import ts from "typescript";
import {r366BrowserFiles,r366BrowserFingerprint} from "./ifc-r366-browser-sweep";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site";
const root=import.meta.dirname,workspace=resolve("."),baseline="ca1c5fc8b22480813df4294b2dbe7bfbf4e71182d6e63d4025e48e9ebabe8c4e";
const pin="8b3ae78d4953dd5db45c30b3dbb63dde03b94cb3a89ca131b907ed0b4b7890d8";
const normal=resolve(root,"🗑️generated/r369-a"),authenticated=resolve(root,"🗑️generated/r369-auth");
const added=["ifc-r368-normal-open-browser.test.ts","ifc-texture-owned-preview-browser.test.ts"].map(file=>resolve(root,file));
export const r369BrowserFiles=[...r366BrowserFiles,...added];
assert.equal(r369BrowserFiles.length,406);assert.equal(new Set(r369BrowserFiles).size,406);
export const r369BrowserSlices=[
 ...Array.from({length:14},(_,index)=>r366BrowserFiles.slice(Math.floor(index*r366BrowserFiles.length/14),Math.floor((index+1)*r366BrowserFiles.length/14))),
 [added[0]!],[added[1]!],
];
assert.equal(r369BrowserSlices.flat().length,406);
const inputs=[
 resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc"),
 resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/tessellation-with-pixel-texture.ifc"),
 resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts"),
];
const resolveLocal=(from:string,ref:string)=>{
 const path=resolve(dirname(from),ref),choices=[path,path+".ts",path+".tsx",path+".json",path+".mjs",path.replace(/[.]js$/u,".ts")];
 const found=choices.find(candidate=>existsSync(candidate));assert.ok(found,"Missing local test dependency "+ref+" from "+from);return found;
};
/** 🧾 Binds frozen baseline, exact new tests, sources, fixtures and harness dependencies. */
export async function r369BrowserFingerprint():Promise<string>{
 assert.equal(await r366BrowserFingerprint(),baseline);
 const hash=createHash("sha256").update(baseline).update(JSON.stringify(r369BrowserSlices.map(files=>files.map(file=>basename(file)))));
 const pending=[...added,...inputs,import.meta.path],seen=new Set<string>();
 for(const file of pending){
  if(seen.has(file))continue;assert.ok(file.startsWith(workspace+sep),file);seen.add(file);
  const bytes=await readFile(file);hash.update(JSON.stringify(relative(workspace,file).split(sep).join("/"))).update(createHash("sha256").update(bytes).digest());
  if(file===import.meta.path||!/[.](?:ts|tsx|mjs|js)$/u.test(file))continue;
  for(const entry of ts.preProcessFile(bytes.toString("utf8"),true,true).importedFiles)if(entry.fileName.startsWith("."))pending.push(resolveLocal(file,entry.fileName));
 }
 return hash.digest("hex");
}
if(import.meta.main){
 const [candidateArgument,authArgument,expected,expectedCases]=Bun.argv.slice(2);
 if(candidateArgument==="--fingerprint")console.log(JSON.stringify({cases:r369BrowserFiles.length,slices:r369BrowserSlices.length,caseManifest:await r369BrowserFingerprint()}));
 else{
  assert.equal(resolve(candidateArgument??""),normal);assert.equal(resolve(authArgument??""),authenticated);assert.equal(expected,pin);assert.match(expectedCases??"",/^[0-9a-f]{64}$/u);
  const candidate=normal,caseManifest=await r369BrowserFingerprint();assert.equal(caseManifest,expectedCases);
  const verify=async()=>{assert.equal((await inspectStandaloneIfcPages(candidate)).sha256,pin);assert.equal((await readPinnedStandaloneIfcSite(authenticated,pin)).size,10);assert.equal(await r369BrowserFingerprint(),caseManifest)};
  await verify();const outcomes:number[]=[];
  for(const [index,files] of r369BrowserSlices.entries()){
   await verify();const site=index===15?authenticated:candidate;
   const run=Bun.spawn(["repo","tools","exec","--light","bun","--","test",...files],{env:{...process.env,IFC_POC_TEST_DIR:site,IFC_POC_TEST_MANIFEST:pin},stdin:"inherit",stdout:"inherit",stderr:"inherit"});
   const exit=await run.exited;outcomes.push(exit);await verify();
   console.log(JSON.stringify({slice:index+"/16",candidate:site,manifestSha256:pin,caseManifest,cases:files.map(file=>basename(file)),exit}));
   if(exit===130||exit===137||exit===143)process.exit(exit);
  }
  console.log(JSON.stringify({candidate,manifestSha256:pin,caseManifest,outcomes}));process.exitCode=outcomes.some(exit=>exit!==0)?1:0;
 }
}
