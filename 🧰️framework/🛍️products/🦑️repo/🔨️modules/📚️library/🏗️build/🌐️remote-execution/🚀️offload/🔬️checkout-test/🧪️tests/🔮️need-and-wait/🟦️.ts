import {expect,test} from "bun:test";
import {mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {offloadCheckoutTestV1} from "../../🔌️client/🟦️.ts";
import {checkoutTestNeedV1,CHECKOUT_TEST_POLICY_V1} from "../../📐️policy/🟦️.ts";
import type {OffloadSessionV1} from "../../../🟦️.ts";

const rules=CHECKOUT_TEST_POLICY_V1.measured;
const replica=(peers:readonly string[]) =>({origin:"g1-server",cut:async()=>({"g1-server":{segment:1,bytes:1}}),ready:async()=>({ready:true,detail:"ready"}),digest:()=>"a".repeat(64),peers:async()=>peers}) as never;
const session:OffloadSessionV1={endpoint:"http://x",content:{} as never,instance:"main",token:undefined,executionToken:undefined,workspace:undefined};
const scratch=(run:(directory:string)=>Promise<void>)=>async()=>{const directory=realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"checkout-need-")));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const built=async()=>({digest:{hash:"b".repeat(64),size:1},release:async()=>undefined,repair:async()=>undefined}) as never;

test("the need of a gate is the learned peak with the margin of the policy within its bounds, the declared need before any run was measured",()=>{
 expect(checkoutTestNeedV1(2304,undefined)).toBe(2304);expect(checkoutTestNeedV1(undefined,undefined)).toBeUndefined();
 expect(checkoutTestNeedV1(3600,2000)).toBe(Math.ceil(2000*rules.marginBasisPoints/10000));
 expect(checkoutTestNeedV1(3600,100)).toBe(rules.minimumMegabytes);expect(checkoutTestNeedV1(3600,99999)).toBe(rules.maximumMegabytes);
 expect(checkoutTestNeedV1(3600,0)).toBe(3600);expect(checkoutTestNeedV1(3600,Number.NaN)).toBe(3600);
});

test("a gate that ran asks the next time for the megabytes its worker measured, not for the class need",scratch(async directory=>{
 const asked:string[]=[],result={version:1,origin:"g1-m09",cut:{"g1-m09":{segment:1,bytes:1}},result:{kind:"typecheck",exitCode:0,tail:""}};
 const ports=(peak:number|undefined)=>({replica:replica(["g1-m09"]),openSession:async()=>session,ship:(async(input:{platform:readonly {name:string;value:string}[]})=>{asked.push(input.platform.find(row=>row.name==="semio-peak-mb")!.value);return built();}) as never,execute:(async()=>({kind:"done",actionResult:{},cached:false,origin:"g1-m09"})) as never,read:(async()=>({stdout:Buffer.from(JSON.stringify(result)),stderr:Buffer.alloc(0),exitCode:0,...peak===undefined?{}:{peakMegabytes:peak}})) as never});
 const ask=(peak:number|undefined)=>offloadCheckoutTestV1({root:directory,memoRoot:directory,environment:{},file:"lib/a.ts",overlay:{value:{entries:[{path:"lib/a.ts",op:"write",base:"a".repeat(64),after:"a".repeat(64)}],gate:{kind:"typecheck",paths:["lib/a.ts"]}},bytes:new Map([["a".repeat(64),new Uint8Array([1])]])},budgetSeconds:60,language:"en",ports:ports(peak)});
 expect(await ask(2000)).toMatchObject({kind:"done"});
 expect(await ask(undefined)).toMatchObject({kind:"done"});
 expect(Number(asked[0])).toBeGreaterThan(Number(asked[1]));
 expect(Number(asked[1])).toBe(Math.ceil(2000*rules.marginBasisPoints/10000));
}));

test("a busy fleet answers with the soonest prediction of the scheduler across the machines it asked, and with none when no scheduler predicted one",scratch(async directory=>{
 let calls=0,clock=0;
 const predictions=[20000,undefined,12000,undefined];
 const ports=(values:readonly (number|undefined)[])=>({replica:replica(["g1-m09","g1-m10"]),openSession:async()=>session,ship:built,now:()=>clock,sleep:(async(milliseconds:number)=>{clock+=milliseconds;}) as never,execute:(async()=>{const after=values[calls++%values.length];return {kind:"declined",reason:"no-idle-machine",detail:"nobody",...after===undefined?{}:{retryAfterMilliseconds:after}};}) as never});
 const ask=(values:readonly (number|undefined)[])=>offloadCheckoutTestV1({root:directory,memoRoot:directory,environment:{},file:"lib/a.ts",budgetSeconds:60,language:"en",retryMilliseconds:7000,ports:ports(values)});
 expect(await ask(predictions)).toEqual({kind:"local",reason:"no-idle-machine",detail:"nobody",submitted:true,retryAfterMilliseconds:12000});
 calls=0;clock=0;
 const none=await ask([undefined]);
 expect(none).toEqual({kind:"local",reason:"no-idle-machine",detail:"nobody",submitted:true});
}));
