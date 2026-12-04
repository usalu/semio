import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {shareFleetAttestationsV1} from "../🟦️.ts";

const frame=(manifest:string,origin="g1-a")=>{
 const document=JSON.stringify({originId:origin,manifest});
 return {type:"attestation" as const,origin,document,older:false,digest:createHash("sha256").update(document).digest("hex")};
};

test("one request shares checked documents only with its own store and leaves other requests fresh",async()=>{
 const request=shareFleetAttestationsV1(),store="/store";
 const first=request.read(store),other=request.read("/other");
 const cancel=new AbortController(),aborted=request.read(store,cancel.signal);
 cancel.abort();
 expect(await aborted.origins).toBeUndefined();
 request.publish(store,{type:"attestation-origins",origins:["g1-a"]});
 expect(await first.origins).toEqual(["g1-a"]);
 expect(await other.origins).toBeUndefined();
 const afterOrigins=new AbortController(),waiting=request.read(store,afterOrigins.signal);
 expect(await waiting.origins).toEqual(["g1-a"]);
 afterOrigins.abort();
 expect(await waiting.records).toBeUndefined();
 request.publish(store,frame("first"));
 request.publish(store,{type:"attestations-complete",complete:true});
 expect((await first.records)?.["g1-a"]?.manifest).toBe("first");
 const next=shareFleetAttestationsV1(),observation=next.read(store);
 next.publish(store,{type:"attestation-origins",origins:["g1-a"]});
 next.publish(store,frame("second"));
 next.publish(store,{type:"attestations-complete",complete:true});
 expect((await observation.records)?.["g1-a"]?.manifest).toBe("second");
 expect((await first.records)?.["g1-a"]?.manifest).toBe("first");
});

test("an incomplete or altered publication cannot replace an independent attestation read",async()=>{
 for(const damaged of [true,false]){
  const request=shareFleetAttestationsV1(),observation=request.read("/store");
  request.publish("/store",{type:"attestation-origins",origins:["g1-a"]});
  request.publish("/store",{...frame("current"),...damaged?{digest:"f".repeat(64)}:{}});
  if(damaged)request.publish("/store",{type:"attestations-complete",complete:true});
  else request.close();
  expect(await observation.records).toBeUndefined();
 }
});


test("parallel documents are returned in the published origin order",async()=>{
 const request=shareFleetAttestationsV1(),store="/store",observation=request.read(store);
 request.publish(store,{type:"attestation-origins",origins:["g1-a","g1-b"]});
 request.publish(store,frame("one","g1-b"));
 request.publish(store,frame("two","g1-a"));
 request.publish(store,{type:"attestations-complete",complete:true});
 expect(Object.keys(await observation.records??{})).toEqual(["g1-a","g1-b"]);
});
