import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import contract from "../🧬️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import {compareNormsRendererRoutingV1} from "../🟦️.ts";

test("retained routing matches only the closed authored identity set",async()=>{
 const db=new Database(":memory:");try{
  db.run("create table identities (path text primary key, source text, code text)");
  for(const row of fixture.cases){
   db.run("delete from identities");contract.files.forEach((path,index)=>db.run("insert into identities values (?,?,?)",[path,"same",row.changed&&index===0?"changed":"same"]));
   const oracle=(db.query("select count(*)=0 as ok from identities where source<>code").get() as {ok:number}).ok===1&&!row.cancelled;
   expect(oracle).toBe(row.accepted);let calls=0;const controller=new AbortController();if(row.cancelled)controller.abort(new Error("cancelled"));
   const check=compareNormsRendererRoutingV1("/cut","/code",async files=>{calls++;expect(files).toEqual(contract.files);},controller.signal,async path=>{const code=path.startsWith("/code/");const local=path.slice(code?6:5);return (db.query(`select ${code?"code":"source"} as digest from identities where path=?`).get(local) as {digest:string}).digest;});
   if(oracle){await expect(check).resolves.toBeUndefined();expect(calls).toBe(2);}else await expect(check).rejects.toThrow(row.cancelled?"cancelled":"Retained renderer routing differs");
  }
 }finally{db.close();}
});
