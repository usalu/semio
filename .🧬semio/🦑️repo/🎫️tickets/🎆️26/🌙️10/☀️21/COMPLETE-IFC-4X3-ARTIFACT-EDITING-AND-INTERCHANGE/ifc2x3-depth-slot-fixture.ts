/** 📏 Isolates the authentic IFC2X3 wall's STEP edit from other browser test runtimes. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
import cases from "./ifc2x3-wall-depth-cases.json";

export const nativeDepthSlotScript=import.meta.path;

if(import.meta.main){
  const scanner=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/column-depth-source.ts");
  const {depthSpan}=await import(scanner);
  const control={signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}};
  const source=await Bun.file(resolve(cases.fixture)).text();
  const original=await depthSpan(source,270541n,control);
  const edited=source.slice(0,original.start)+"600."+source.slice(original.end);
  const changed=await depthSpan(edited,270541n,control);
  await assert.rejects(depthSpan(source,270549n,control));
  console.log(JSON.stringify({nativeDepthSlot:{
    original:original.raw,changed:changed.raw,
    samePrefix:edited.slice(0,original.start)===source.slice(0,original.start),
    sameSuffix:edited.slice(changed.end)===source.slice(original.end),
    unsupportedRefused:true,
  }}));
}
