import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {snapshotRequireRemoteStoreV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

test("only explicit remote test execution requires the fleet store before capture",async()=>{
 const db=new Database(":memory:");
 try{
  for(const entry of fixture){
   let probes=0;
   const call=snapshotRequireRemoteStoreV1({root:"/checkout",operation:[entry.operation,...entry.arguments],environment:{SEMIO_LANGUAGE:"en"}},async root=>{expect(root).toBe("/checkout");probes++;return entry.store as "ok"|"missing";});
   const end=entry.arguments.indexOf("--"),head=end===-1?entry.arguments:entry.arguments.slice(0,end);
   const answer=db.query("SELECT ?1='test-file' AND ?2=1 AND ?3=0 AS probe").get(entry.operation,Number(head.includes("--remote-only")),Number(head.includes("--dry-run")||head.includes("--affected"))) as {probe:number};
   if(entry.refused)await expect(call).rejects.toThrow("shared fleet store");
   else await expect(call).resolves.toBeUndefined();
   expect(probes).toBe(answer.probe);
   expect(probes).toBe(entry.probes);
  }
 }finally{db.close();}
});
