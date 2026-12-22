import {test,expect} from "bun:test";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import rows from "./🔣️route.json" with {type:"json"};
import {rootDevPlaygroundRequestV1} from "../../../🌱️birth/📨️playground-request/🟦️.ts";
import {dispatchRetainedBrowserColdV1} from "../🟦️.ts";

test("exact cold requests dispatch once and emit only authenticated bounded readiness",async()=>{
 const validate=new Ajv({strict:false}).compile(schema),digest="a".repeat(64);
 for(const row of rows){let calls=0;const emitted:string[]=[];const request=rootDevPlaygroundRequestV1(row.argv);
  const selected=await dispatchRetainedBrowserColdV1("/workspace",{} as never,row.argv,request,async(_w,_i,argv,actual,ready)=>{calls++;expect(argv).toEqual(row.argv);expect(actual).toBe(digest);await ready({pid:42,port:4321,sourceDigest:digest,owner:"private"});},line=>{emitted.push(line)});
  expect(selected).toBe(row.cold);expect(calls).toBe(Number(row.cold));if(row.cold){expect(emitted).toHaveLength(1);const record=JSON.parse(emitted[0]!);expect(validate(record)).toBe(true);expect(record).toEqual({type:"retained-browser-ready",variant:request!.variant,sourceDigest:digest,pid:42,port:4321});}else expect(emitted).toEqual([]);
 }
 const request=rootDevPlaygroundRequestV1(rows.find(row=>row.cold)!.argv)!;
 await expect(dispatchRetainedBrowserColdV1("/workspace",{} as never,[],request,async(_w,_i,_a,_d,ready)=>ready({pid:1,port:0,sourceDigest:digest,owner:"private"}),()=>{})).rejects.toThrow();
 await expect(dispatchRetainedBrowserColdV1("/workspace",{} as never,[],request,async(_w,_i,_a,_d,ready)=>ready({pid:1,port:1234,sourceDigest:"b".repeat(64),owner:"private"}),()=>{})).rejects.toThrow();
 await expect(dispatchRetainedBrowserColdV1("/workspace",{} as never,[],request,async(_w,_i,_a,_d,ready)=>{const identity={pid:1,port:1234,sourceDigest:digest,owner:"private"};await ready(identity);await ready(identity);},()=>{})).rejects.toThrow("readiness repeated");
 await expect(dispatchRetainedBrowserColdV1("/workspace",{} as never,[],request,async()=>{throw Error("missing completion")},()=>{})).rejects.toThrow("missing completion");
});

test("both actual authenticated entries dispatch before prepared work",()=>{
 for(const file of ["../../../🟦️.ts","../../📸️prepared/📥️entry.ts"]){const source=readFileSync(new URL(file,import.meta.url),"utf8");expect(source).toContain("dispatchRetainedBrowserColdV1(");expect(source.indexOf("dispatchRetainedBrowserColdV1(")).toBeLessThan(source.lastIndexOf("withPreparedPlaygroundCutChildV1("));}
});
