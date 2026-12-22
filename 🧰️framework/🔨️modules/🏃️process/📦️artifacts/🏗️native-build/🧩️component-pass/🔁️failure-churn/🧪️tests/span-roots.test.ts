import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {resolve} from "node:path";
import {failedCompilerMessageFilesV1,failedPassConcurrentEditV1} from "../🟦️.ts";
import cases from "./🔣️span-roots.json" with {type:"json"};

test("failed compiler spans use evidenced roots and report actual vanished inputs",async()=>{
 const root=resolve("checkout"),workspace=resolve(root,"hub"),database=new Database(":memory:");
 try{for(const row of cases){
  const present=JSON.stringify([...row.present, ...(row.vanished && row.expected ? [row.expected] : [])].map(path=>resolve(root,path)));
  const has=(path:string)=>Boolean((database.query("select exists(select 1 from json_each(?1) where value=?2) yes").get(present,path) as {yes:number}).yes);
  const files=failedCompilerMessageFilesV1({package_id:"path+file:///hub/pkg#pkg@1.0",manifest_path:resolve(root,"hub/pkg/Cargo.toml"),message:{spans:[{file_name:row.span,is_primary:true}]}},root,workspace,true,has);
  const expected=row.expected===null?undefined:resolve(root,row.expected);
  expect(files,row.name).toEqual(expected===undefined?[]:[expected]);
  const edit=await failedPassConcurrentEditV1({startedMs:2,files,recheck:async()=>{},modifiedMs:path=>row.vanished&&path===expected?undefined:has(path)?1:undefined});
  expect(edit?.reason,row.name).toBe(row.vanished?"vanished":undefined);
  if(row.vanished)expect(edit?.path,row.name).toBe(expected);
 }}finally{database.close();}
});
