import {expect,test} from "bun:test";
import {SEALED_FALLBACK_ENV_V1,sealedFallbackOfV1,sealedFallbackWireV1} from "../🟦️.ts";

const row=(index:number)=>({path:"p"+index,line:index,column:1,message:"m"});

test("the wire form round-trips and keeps at most the declared rows",()=>{
 const wire=sealedFallbackWireV1("d",5,Array.from({length:12},(_,index)=>row(index)),8),value=sealedFallbackOfV1({[SEALED_FALLBACK_ENV_V1]:wire});
 expect(value?.digest).toBe("d");expect(value?.promotedAtMs).toBe(5);expect(value?.rows.length).toBe(8);
 expect(JSON.parse(wire)).toEqual({version:1,digest:"d",promotedAtMs:5,rows:Array.from({length:8},(_,index)=>row(index))});
});

test("anything but the exact wire form is no fallback",()=>{
 for(const wire of [undefined,"","{","[]",'{"version":2}','{"version":1,"digest":"d","promotedAtMs":"x","rows":[]}'])expect(sealedFallbackOfV1({[SEALED_FALLBACK_ENV_V1]:wire})).toBeUndefined();
});
