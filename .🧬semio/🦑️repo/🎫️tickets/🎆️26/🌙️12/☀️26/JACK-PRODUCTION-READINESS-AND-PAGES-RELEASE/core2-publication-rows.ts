import assert from "node:assert/strict";
import {readJackPublicationRowsV2} from "./o2-final-proof";
import pins from "./core2-steady-pins.json";

/** 🧩️ Projects the full frozen release cut around its six exact compact successor files. */
export async function publicationRowsForCore2V1(generated:string,phase:"before"|"after"){
 const original=await readJackPublicationRowsV2(generated);
 const rows=[...original.files,...original.transport,...original.peers];
 const files=new Map(rows.map(row=>[row.path,row.sha]));
 const deletes=new Set(original.deletes);
 const oldR=new Map(original.r.map(row=>[row.path,row.sha]));
 assert.equal(files.size,rows.length);
 assert.equal(deletes.size,original.deletes.length);
 assert.equal(oldR.size,pins.r.length);
 for(const row of pins.r)assert.equal(oldR.get(row.path),row.sha256,row.path);
 let overlap=0;
 for(const {path,base,after} of pins.candidate){
  assert(!deletes.has(path),path);
  if(files.has(path)){
   assert.equal(oldR.get(path),base,path);
   assert.equal(files.get(path),base,path);
   overlap++;
  }
  const value=phase==="before"?base:after;
  if(value===null)deletes.add(path);
  else files.set(path,value);
 }
 assert.equal(overlap,2);
 return {files:[...files].map(([path,sha])=>({path,sha})),deletes:[...deletes]};
}
