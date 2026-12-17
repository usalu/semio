import {expect,test} from "bun:test";
import {downloadBlobsV1,installFleetUnitV1} from "../🟦️.ts";
import rows from "./🔣️cancel.json" with {type:"json"};
test("fleet adoption stops on turn cancellation before installing",async()=>{
 for(const row of rows){const stop=new AbortController();let lookup=0,download=0;const client={getResult:async(_key:string,signal?:AbortSignal)=>{lookup++;expect(signal).toBe(stop.signal);if(row.stage==="lookup")stop.abort();return new Uint8Array();},getBlob:async(_hash:string,_size:number,signal?:AbortSignal)=>{download++;expect(signal).toBe(stop.signal);if(row.stage==="download")stop.abort();return new Uint8Array([1]);}};
  if(row.stage==="before")stop.abort();if(row.stage==="download"){expect(await downloadBlobsV1(client as never,new Map([["a".repeat(64),1]]),stop.signal)).toBeUndefined();}else{const result=await installFleetUnitV1({client:client as never,root:"unused",localKey:"a",key:"b",slot:"c",platform:{} as never,roots:[],signal:stop.signal});expect(result).toBe("fault");}
  expect(lookup,row.stage).toBe(row.lookup);expect(download,row.stage).toBe(row.download);
 }
});
