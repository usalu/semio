/** 📼 Completes the untouched R369 regression slices after the prior process ended. */
import assert from "node:assert/strict";
import {basename,resolve} from "node:path";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {r369BrowserFingerprint,r369BrowserSlices} from "./ifc-r369-browser-sweep.ts";

export const r369ResumeFrom=4;
const root=import.meta.dirname, normal=resolve(root,"🗑️generated/r369-a"),authenticated=resolve(root,"🗑️generated/r369-auth");
const pin="8b3ae78d4953dd5db45c30b3dbb63dde03b94cb3a89ca131b907ed0b4b7890d8";
const registry="64b887563fedc189e73e97cb75efdd4d7f044bab68f94c53fb7083fe533345de";

if(import.meta.main){
 const verify=async()=>{
  assert.equal((await inspectStandaloneIfcPages(normal)).sha256,pin);
  assert.equal((await readPinnedStandaloneIfcSite(authenticated,pin)).size,10);
  assert.equal(await r369BrowserFingerprint(),registry);
 };
 const outcomes:number[]=[];
 for(let index=r369ResumeFrom;index<r369BrowserSlices.length;index++){
  await verify();
  const candidate=index===15?authenticated:normal,files=r369BrowserSlices[index]!;
  const child=Bun.spawn(["repo","tools","exec","--light","bun","--","test",...files],{
   env:{...process.env,IFC_POC_TEST_DIR:candidate,IFC_POC_TEST_MANIFEST:pin},
   stdin:"inherit",stdout:"inherit",stderr:"inherit",
  });
  const exit=await child.exited;
  await verify();
  outcomes.push(exit);
  console.log(JSON.stringify({slice:index+"/16",candidate,manifestSha256:pin,caseManifest:registry,cases:files.map(file=>basename(file)),exit}));
  if([130,137,143].includes(exit))process.exit(exit);
 }
 console.log(JSON.stringify({candidate:normal,manifestSha256:pin,caseManifest:registry,from:r369ResumeFrom,outcomes}));
 process.exitCode=outcomes.some(exit=>exit!==0)?1:0;
}
