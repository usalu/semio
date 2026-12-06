import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {snapshotUnmaterializedEntriesV1} from "../🟦️.ts";
import fixture from "./materialized.json" with {type:"json"};
import schema from "../materialized.json" with {type:"json"};

test("snapshot materialization returns the same ordered defects across batch boundaries", async()=>{
 const root=mkdtempSync(join(tmpdir(),"sm-"));
 const binary=process.env.SEMIO_NATIVE_MATERIALIZATION_TEST_REPO,prior=process.env.SEMIO_TOOL_SOURCE_SNAPSHOT;
 try{
  mkdirSync(join(root,"sub"));mkdirSync(join(root,"dir"));
  for(const name of ["a","sub/b","empty"])writeFileSync(join(root,name),name==="empty"?"":"abc",{mode:0o644});
  if(process.platform!=="win32")symlinkSync("a",join(root,"link"));
  function* rows():Generator<readonly [string,string,string|null]>{
   const count=schema.definitions.Protocol.const.maximumFiles+3;
   for(let n=0;n<count;n++){
    const [path,size,execute]=fixture.rows[n%fixture.rows.length] as [string,number,boolean];
    yield [path,`${size}:0:0:${execute?"x":"-"}:`,null];
   }
   if(process.platform!=="win32"){yield ["link","1:0:0:-:a","link:a"];yield ["link","1:0:0:-:b","link:b"];}
  }
  delete process.env.SEMIO_TOOL_SOURCE_SNAPSHOT;
  const portable=await snapshotUnmaterializedEntriesV1(root,rows());
  const expected=Array.from(rows()).filter((row,i)=>i<schema.definitions.Protocol.const.maximumFiles+3?fixture.missingUnix.includes(i%fixture.rows.length):row[2]==="link:b").map(row=>row[0]);
  expect(portable).toEqual(expected);
  if(binary){
   process.env.SEMIO_TOOL_SOURCE_SNAPSHOT=binary;
   expect(await snapshotUnmaterializedEntriesV1(root,rows())).toEqual(expected);
  }
  const stopped=new AbortController();stopped.abort(new Error("stop materialization"));
  await expect(snapshotUnmaterializedEntriesV1(root,rows(),stopped.signal)).rejects.toThrow("stop materialization");
 }finally{
  if(prior===undefined)delete process.env.SEMIO_TOOL_SOURCE_SNAPSHOT;else process.env.SEMIO_TOOL_SOURCE_SNAPSHOT=prior;
  rmSync(root,{force:true,recursive:true});
 }
});
