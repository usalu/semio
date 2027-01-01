/** 🔑 Admits exact R367 source before or after its ordinary installation. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {readR366ReleaseSource} from "./ifc-r366-release-source";
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const receipt=readFileSync(resolve(import.meta.dirname,"ifc-r367-source-plan.json"),"utf8");
assert.equal(sha(receipt),"b0a2bf73f17f6bbfe9a6aed5e42c9a9a055f4b3e752d2a5a1204728bb733721b");
const earlier=readFileSync(resolve(import.meta.dirname,"ifc-r366-source-plan.json"),"utf8");
assert.equal(sha(earlier),"70ab7667d3c7fb5f00396a28f0292e2eaa979594bd7689bf80b580da5379fb7f");
type Row={file:string;before:string|null;after:string|null;bytes:number};
const rows=(JSON.parse(receipt).files as Row[]).map(row=>({...row,path:resolve(row.file)}));
const previous=new Set((JSON.parse(earlier).files as Row[]).map(row=>resolve(row.file)));
const extra=rows.filter(row=>!previous.has(row.path));
assert.equal(rows.length,19);assert.equal(extra.length,3);assert.equal(rows.filter(row=>row.after===null).length,2);assert.equal(new Set(rows.map(row=>row.path)).size,rows.length);
const defaultRead=(path:string):string|undefined=>{try{return readFileSync(path,"utf8")}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;throw error}};
const matches=(value:string|undefined,digest:string|null)=>digest===null?value===undefined:value!==undefined&&sha(value)===digest;
/** 🧷 Rejects mixed R367 source, including helper and retired paths. */
export async function readR367ReleaseSource(read:(path:string)=>string|undefined=defaultRead):Promise<Map<string,string>>{
 const snapshot=new Map(rows.map(row=>[row.path,read(row.path)]));
 const installed=rows.every(row=>matches(snapshot.get(row.path),row.after));
 let values:ReadonlyMap<string,string>;
 if(installed)values=new Map(rows.filter(row=>row.after!==null).map(row=>[row.path,snapshot.get(row.path)!]));
 else{
  assert.ok(extra.every(row=>matches(snapshot.get(row.path),row.before)),"R367 source is partial or changed");
  await readR366ReleaseSource(path=>snapshot.get(path));
  values=(await import("./ifc-standalone-r367-portable.ts")).updates;
 }
 assert.equal(values.size,17);
 for(const row of rows)if(row.after!==null){const source=values.get(row.path);assert.ok(source!==undefined,row.path);assert.equal(sha(source),row.after,row.path);assert.equal(Buffer.byteLength(source),row.bytes,row.path)}
 return new Map(values);
}
