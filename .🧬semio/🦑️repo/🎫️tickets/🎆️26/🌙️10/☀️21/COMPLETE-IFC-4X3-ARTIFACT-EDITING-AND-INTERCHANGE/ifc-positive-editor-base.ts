/** 📚 Captures only the fully installed, authenticated R370 source cut. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstatSync,readFileSync} from "node:fs";
import {resolve} from "node:path";
import retiredPlan from "./ifc-r366-source-plan.json";
const digest=(text:string)=>createHash("sha256").update(text).digest("hex");
assert.equal(digest(readFileSync(resolve(import.meta.dirname,"ifc-r366-source-plan.json"),"utf8")),"70ab7667d3c7fb5f00396a28f0292e2eaa979594bd7689bf80b580da5379fb7f");
const predecessor=readFileSync(resolve(import.meta.dirname,"ifc-r370-predecessor.json"),"utf8");assert.equal(digest(predecessor),"59bb8c5668c2e12a45b63648fd6e16d42285f706d30ebc61fc7765387a5af842");
const receipt=JSON.parse(predecessor) as {version:number;scope:string;files:{file:string;after:string;bytes:number}[]};assert.equal(receipt.version,1);assert.equal(receipt.files.length,20);assert.equal(new Set(receipt.files.map(x=>x.file)).size,20);
const texture="615daf0e27a884a05b85311cd2b603ad6c4e947ac25d67159bccf4f86607542d";
/** 🛡️ Rejects missing, partially installed, symlinked or modified source postimages. */
export function capturePositiveEditorBase(read:(path:string)=>string|undefined):Map<string,string>{
 const result=new Map<string,string>(),retired=retiredPlan.files.filter(row=>row.after===null);assert.equal(retired.length,2);
 for(const row of retired)assert.equal(read(resolve(row.file)),undefined,"retired source returned");
 for(const row of receipt.files){const path=resolve(row.file),text=read(path),changed=row.file.endsWith("/🧪️prototype/texture.ts");assert.ok(text!==undefined,path);assert.equal(Buffer.byteLength(text),changed?5861:row.bytes,path);assert.equal(digest(text),changed?texture:row.after,path);result.set(path,text);}
 return result;
}
/** 📦 Captures the current filesystem once for the candidate. */
export function currentPositiveEditorBase(){return capturePositiveEditorBase(path=>{const stat=lstatSync(path,{throwIfNoEntry:false});if(!stat)return undefined;assert.ok(stat.isFile()&&!stat.isSymbolicLink(),path);return readFileSync(path,"utf8");});}
