/** 🛡️ Admits the complete exact R369 ordinary source for the bounded signed-repeat successor. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import r366Plan from "./ifc-r366-source-plan.json";

const digest=(text:string)=>createHash("sha256").update(text).digest("hex");
const receipt=readFileSync(resolve(import.meta.dirname,"ifc-r370-predecessor.json"),"utf8");
assert.equal(digest(receipt),"59bb8c5668c2e12a45b63648fd6e16d42285f706d30ebc61fc7765387a5af842");
const predecessor=JSON.parse(receipt) as {version:number;scope:string;files:{file:string;after:string;bytes:number}[]};
assert.equal(predecessor.version,1);
assert.equal(predecessor.scope,"ifc-standalone-earlier-open-and-source-owned-texture");
assert.equal(predecessor.files.length,20);
assert.equal(new Set(predecessor.files.map(row=>row.file)).size,20);
const retired=r366Plan.files.filter(row=>row.after===null);
assert.equal(retired.length,2);

/** 📚 Captures ordinary source once while rejecting mixed, stale and reintroduced dependencies. */
export function captureR370Predecessor(read:(path:string)=>string|undefined):Map<string,string>|undefined{
 if(retired.some(row=>read(resolve(row.file))!==undefined))return;
 const result=new Map<string,string>();
 for(const row of predecessor.files){
  const path=resolve(row.file),text=read(path);
  if(text===undefined||Buffer.byteLength(text)!==row.bytes||digest(text)!==row.after)return;
  result.set(path,text);
 }
 return result;
}
