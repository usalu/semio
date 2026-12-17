import {expect,test} from "bun:test";
import {publishRootHintByKeyV1,rootHintBytesV1} from "../../🟦️.ts";
import rows from "./🔣️cancel.json" with {type:"json"};
test("root hint publication observes enclosing cancellation",async()=>{
 for(const row of rows){const stop=new AbortController();let store=0,fetch=0;const client={settings:{upload:true},usable:()=>true,storeResult:async(_key:string,_bytes:Uint8Array,_slot:string,signal?:AbortSignal)=>{store++;expect(signal).toBe(stop.signal);if(row.stage==="store")stop.abort();return "diverged";},getResult:async(_key:string,signal?:AbortSignal)=>{fetch++;expect(signal).toBe(stop.signal);if(row.stage==="fetch")stop.abort();return rootHintBytesV1(["workspace"]);}};
  if(row.stage==="before")stop.abort();const result=await publishRootHintByKeyV1(client as never,"key",["workspace"],stop.signal);expect(store,row.stage).toBe(row.store);expect(fetch,row.stage).toBe(row.fetch);expect(result!==undefined,row.stage).toBe(row.result);
 }
});
