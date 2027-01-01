import {expect,mock,test} from "bun:test";
import * as real from "node:child_process";
let hang=false,asked=0;const spawnSync=real.spawnSync;
mock.module("node:child_process",()=>({...real,spawnSync:(...a:any[])=>{asked++;return hang?{status:null,stdout:"",signal:"SIGTERM",error:new Error("ETIMEDOUT")}:(spawnSync as any)(...a);}}));
test("another account's process whose table answer times out once",async()=>{
 const {processAliveV1}=await import(process.env.STATUS!),at=Date.now();
 hang=true;const during=processAliveV1(1,at);hang=false;
 console.log("while ps times out:",during,"| afterwards, same command:",processAliveV1(1,at),"| another time stamp:",processAliveV1(1,at+1),"| ps asked",asked);
});
