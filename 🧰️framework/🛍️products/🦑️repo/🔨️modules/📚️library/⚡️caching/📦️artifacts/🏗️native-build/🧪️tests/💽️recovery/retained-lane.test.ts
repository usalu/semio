import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./retained-lane.json" with {type:"json"};
import {retryRetainedArtifactV1} from "../../💽️recovery/🟦️.ts";
import {planSpaceEvictionV1} from "../../../../🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts";
import * as routing from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {withRetainedOperationsV1,withRetainedOperationV1} from "../../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🪢️lifetime/🟦️.ts";
import {AdmissionTempfailErrorV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts";

test("held lane survives contained retry and releases after every settlement",async()=>{
 const oracle=new Database(":memory:");try{for(const row of cases){
  const envelope=routing.createScriptProcessEnvelope({version:1,owner:"fixture:retained-lane",maximumElapsedMilliseconds:0},{fixture:row.kind},Date.now()),events:string[]=[],stop=new AbortController(),reason=Error("cancel"),hard=Error("hard");let held=false,attempts=0;
  const operation=routing.withScriptProcessEnvelope(envelope,async original=>{const parent=routing.createIssuedResourceControlV1(original,"fixture:lane",0,stop.signal);
   try{held=true;await withRetainedOperationsV1(parent,16,async lifetime=>{
    const run=()=>retryRetainedArtifactV1(parent,child=>withRetainedOperationV1(lifetime,child,async()=>{events.push("attempt:"+(++attempts));if(row.kind==="terminal")throw hard;if(attempts===1)throw new AdmissionTempfailErrorV1("waited");return "built";}),{wait:async()=>{events.push("wait");expect(planSpaceEvictionV1([{id:"held",claimed:held,lastUsedMs:1,crateKey:"x"},{id:"other",claimed:false,lastUsedMs:0,crateKey:"y"}])).toEqual(["other"]);if(row.kind==="cancel")stop.abort(reason);},report:()=>{},progress:()=>attempts});
    if(row.kind==="retry")expect(await run()).toBe("built");else await expect(run()).rejects.toBe(row.kind==="terminal"?hard:reason);
   });}finally{held=false;}
  });
  if(row.kind==="cancel")await expect(operation).rejects.toBe(reason);else await operation;
  const expected=oracle.query("select ? as attempts, 0 as held").get(row.attempts) as {attempts:number;held:number};expect({attempts,held:Number(held)}).toEqual(expected);
 }}finally{oracle.close();}
});
