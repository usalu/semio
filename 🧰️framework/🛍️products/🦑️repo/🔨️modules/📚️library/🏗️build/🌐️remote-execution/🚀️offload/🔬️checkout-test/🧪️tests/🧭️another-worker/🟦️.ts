/** 🧭️ Contract: a queued test file is one unpinned action the scheduler holds and never pins machine by machine, a retried file names the workers that failed it in `semio-avoid` and pins none of them, and a local outcome names the machine it came from.
 * @see ../../🔌️client/🟦️.ts */
import {expect,test} from "bun:test";
import {mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {offloadCheckoutTestV1} from "../../🔌️client/🟦️.ts";
import {OFFLOAD_POLICY_V1} from "../../../📐️policy/🟦️.ts";
import type {OffloadSessionV1} from "../../../🟦️.ts";

const replica=(peers:readonly string[])=>({origin:"g1-server",cut:async()=>({"g1-server":{segment:1,bytes:1}}),ready:async()=>({ready:true,detail:"ready"}),digest:()=>"a".repeat(64),peers:async()=>peers}) as never;
const session:OffloadSessionV1={endpoint:"http://x",content:{} as never,instance:"main",token:undefined,executionToken:undefined,workspace:undefined};
const names=OFFLOAD_POLICY_V1.property;
const ask=async(input:Readonly<{queue?:boolean;avoid?:string[];reason:"queue-timeout"|"worker-policy"}>)=>{
 const directory=realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"checkout-another-"))),placed:{pin?:string;avoid?:string;kind?:string}[]=[];
 try{
  const value=(platform:readonly {name:string;value:string}[],name:string)=>platform.find(row=>row.name===name)?.value;
  const ship=(async(shipped:{platform:readonly {name:string;value:string}[]})=>{placed.push({pin:value(shipped.platform,names.pin),avoid:value(shipped.platform,names.avoid),kind:value(shipped.platform,names.offload)});return {digest:{hash:"b".repeat(64),size:1},release:async()=>undefined,repair:async()=>undefined};}) as never;
  const outcome=await offloadCheckoutTestV1({root:directory,memoRoot:directory,environment:{},file:"lib/a.test.ts",budgetSeconds:60,language:"en",retryMilliseconds:0,...input.queue===undefined?{}:{queue:input.queue,queueMilliseconds:1000},...input.avoid===undefined?{}:{avoid:input.avoid},ports:{replica:replica(["g1-m01","g1-m02"]),openSession:async()=>session,ship,execute:(async()=>({kind:"declined",reason:input.reason,detail:"said"})) as never}});
  return {outcome,placed};
 }finally{rmSync(directory,{recursive:true,force:true});}
};

test("a queued file is asked once, unpinned, whatever the peers are",async()=>{
 const {outcome,placed}=await ask({queue:true,reason:"queue-timeout"});
 expect(outcome).toMatchObject({kind:"local",reason:"queue-timeout"});
 expect(placed).toEqual([{pin:undefined,avoid:undefined,kind:names.queueValue}]);
});

test("avoided workers are never pinned and travel as semio-avoid, and a pinned refusal names its machine",async()=>{
 const {outcome,placed}=await ask({avoid:["g1-m01"],reason:"worker-policy"});
 expect(placed.map(row=>row.pin)).toEqual([undefined,"g1-m02"]);
 expect(placed.every(row=>row.avoid==="g1-m01")).toBe(true);
 expect(outcome).toMatchObject({kind:"local",reason:"worker-policy",worker:"g1-m02"});
 const all=await ask({avoid:["g1-m01","g1-m02"],reason:"worker-policy"});
 expect(all.placed.map(row=>row.pin),"every peer avoided: the scheduler still picks among the others").toEqual([undefined]);
});
