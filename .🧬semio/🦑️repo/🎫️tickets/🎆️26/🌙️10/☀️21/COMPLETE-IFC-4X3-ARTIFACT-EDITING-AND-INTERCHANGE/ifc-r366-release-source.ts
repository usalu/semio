/** 🔑 Admits exact complete R366 source before or after its atomic installation. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const receipt=readFileSync(resolve(import.meta.dirname,"ifc-r366-source-plan.json"),"utf8");
assert.equal(sha(receipt),"70ab7667d3c7fb5f00396a28f0292e2eaa979594bd7689bf80b580da5379fb7f");
type Row={file:string;before:string|null;after:string|null;bytes:number};
const rows=(JSON.parse(receipt).files as Row[]).map(row=>({...row,path:resolve(row.file)}));
assert.equal(rows.length,16);assert.equal(rows.filter(row=>row.after===null).length,2);
assert.equal(new Set(rows.map(row=>row.path)).size,rows.length);
const app=rows.find(row=>row.file.endsWith("/app.ts"))!;
const priorApp="9a463aa0163c9bc0aadf98db40fd22b3905622805fae20bfd53ab11d572e4673";
const defaultRead=(path:string):string|undefined=>{try{return readFileSync(path,"utf8")}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;throw error}};
/** 🧷 Rejects mixed or incomplete source states, including retired paths. */
export async function readR366ReleaseSource(read:(path:string)=>string|undefined=defaultRead):Promise<Map<string,string>>{
 const snapshot=new Map(rows.map(row=>[row.path,read(row.path)]));
 const matches=(value:string|undefined,digest:string|null)=>digest===null?value===undefined:value!==undefined&&sha(value)===digest;
 const installed=rows.every(row=>matches(snapshot.get(row.path),row.after));
 const pre=rows.every(row=>matches(snapshot.get(row.path),row.before)||(row.path===app.path&&matches(snapshot.get(row.path),priorApp)));
 assert.ok(installed||pre,"R366 source is partial or changed");
 const values=installed?new Map(rows.filter(row=>row.after!==null).map(row=>[row.path,snapshot.get(row.path)!])):(await import("./ifc-standalone-r366-portable.ts")).updates;
 assert.equal(values.size,14);
 for(const row of rows)if(row.after!==null){const source=values.get(row.path);assert.ok(source!==undefined,row.path);assert.equal(sha(source),row.after,row.path);assert.equal(Buffer.byteLength(source),row.bytes,row.path)}
 return new Map(values);
}
