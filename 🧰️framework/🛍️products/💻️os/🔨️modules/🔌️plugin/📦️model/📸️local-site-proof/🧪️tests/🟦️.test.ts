import {test,expect} from "bun:test";
import Ajv from "ajv";
import {createHash} from "node:crypto";
import {loadProductFunctionsV1} from "@semio-tech/process/testing/extracted-function";
import fixture from "./🔣️cases.json" with {type:"json"};
import schema from "./🔣️schema.json" with {type:"json"};
test("local site source custody follows the independent vectors",async()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const sha=(x:string)=>createHash("sha256").update(x).digest("hex"),reference="reference",manifest='name = "app"',source="source",root="/workspace",cut="/managed/cut",digest="a".repeat(64),signal=new AbortController().signal;
 for(const row of fixture.cases){
  const live=row.lock==="equal"?reference:row.lock,referenceData=row.lock==="forged"?"forged":reference;
  const events:string[]=[],sourceRows=[["🌎️hub/Cargo.lock",sha(("model" in row&&row.model==="live")?live:reference)],["crate/Cargo.toml",sha(manifest)],["crate/a.rs",sha(source)]] as const, model={control:{signal},intent:{cratePath:"crate"},sources:{rows:sourceRows,sourceTreeDigest:"verified"},receipt:{sourceTreeDigest:"verified"},recheck:async()=>events.push("model")};
  const ports={
   componentSourcesV1:(rows:unknown)=>({rows,sourceTreeDigest:rows===sourceRows?"verified":"filtered"}),assertComponentCheckoutProvenanceV1:async(_w:unknown,p:any)=>{const expected=p.sources.find((x:any)=>x[0]==="🌎️hub/Cargo.lock");events.push(expected?"exact":"equivalent");if(row.other==="changed"||expected&&expected[1]!==sha(live))throw Error("changed");},
   checkoutSnapshotBaseV1:()=>"/managed",checkoutSnapshotIdV1:()=>"cut",join:(...x:string[])=>x.join("/"),createHash,
   withExistingCheckoutSnapshotV1:async(_w:unknown,_r:unknown,_s:unknown,body:any)=>{if(row.snapshot==="missing")throw Error("missing");events.push("held");try{return await body({root:cut,digest:row.snapshot==="wrong"?"b".repeat(64):digest})}finally{events.push("released")}},
   readCheckoutSnapshotRowsV1:async()=>new Map([["🌎️hub/Cargo.lock",sha(reference)]]),readPhysicalFileV1:async(p:string)=>({bytes:new TextEncoder().encode(p===cut+"/🌎️hub/Cargo.lock"?referenceData:p===root+"/🌎️hub/Cargo.lock"?live:manifest)}),
   realpath:async(p:string)=>p,relative:(a:string,b:string)=>b.slice(a.length+1),isAbsolute:(p:string)=>p.startsWith("/"),sep:"/",runtimeParseTomlV1:()=>({package:{name:"app"}}),
   cargoLockReachableEquivalentV1:(a:string,b:string,p:string)=>a===reference&&p==="app"&&(b==="equal"||b==="unrelated"||b===reference),TextDecoder,
  };
  const {withLocalSiteSourceProofV1}=await loadProductFunctionsV1(new URL("../🟦️.ts",import.meta.url),["withLocalSiteSourceProofV1"],ports);let published=false;
  try{await withLocalSiteSourceProofV1(root,[model],row.snapshot==="none"?undefined:digest,signal,async(recheck:()=>Promise<void>)=>{await recheck();events.push("publish");published=true;});}catch{}
  expect(published).toBe(row.expected);
  if("model" in row&&row.model==="live")expect(events).toContain("exact");
  if(row.snapshot!=="none"&&row.snapshot!=="missing")expect(events.at(-1)).toBe("released");
 }
});
