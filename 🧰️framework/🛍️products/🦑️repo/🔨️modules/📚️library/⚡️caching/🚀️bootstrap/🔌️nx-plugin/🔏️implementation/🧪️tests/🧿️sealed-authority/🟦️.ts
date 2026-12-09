import{test,expect}from"bun:test";
import{createHash}from"node:crypto";
import{nxBuildDependencySourceChangesFromV1}from"../../🟨️.mjs";
import fixture from"./🔣️.json"with{type:"json"};
const sha=(text:string)=>createHash("sha256").update(text).digest("hex"),reader=globalThis as{__semioCapturedReaderV1?:(path:string)=>Uint8Array|undefined};
/** 🧿️ A sealed implementation compares a source with the sealed bytes it loaded, so a live contract newer than the seal is no change; without a seal the live bytes decide.
 * @see ../../🟨️.mjs */
test("a seal older than the live contract file is not a change but a changed sealed byte is",()=>{
 const path=import.meta.path;
 try{
  for(const row of fixture.cases){
   reader.__semioCapturedReaderV1=row.sealed===null?undefined:name=>name===path?Buffer.from(row.sealed):undefined;
   const rows=[{path,sha256:row.loaded===null?sha(require("node:fs").readFileSync(path,"utf8")):sha(row.loaded)}];
   expect(nxBuildDependencySourceChangesFromV1(rows).length,row.name).toBe(row.changes);
  }
 }finally{delete reader.__semioCapturedReaderV1;}
});
