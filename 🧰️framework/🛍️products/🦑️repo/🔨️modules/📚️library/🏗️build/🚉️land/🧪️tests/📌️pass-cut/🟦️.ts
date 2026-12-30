import {expect,test} from "bun:test";
import {readLandPolicyV1} from "../../🟦️.ts";
import {landRemoteFleetV1} from "../../🛰️remote/🟦️.ts";

const run=async(measurement:boolean)=>{
 const sent:unknown[]=[];let reads=0;
 const offload=(async(input:{cut?:unknown;file:string})=>{sent.push(input.cut);return {kind:"done",origin:"g1-m09",exitCode:0,seconds:1,stderr:"",streamed:false,result:{files:[{file:input.file,status:"passed"}]}};}) as never;
 const port=landRemoteFleetV1("/root",{},{offload,cut:async()=>{reads++;return {"g1-server":{segment:1,bytes:reads}};}},readLandPolicyV1());
 await port({gate:{kind:"tests",paths:["a.test.ts","b.test.ts","c.test.ts"]},changeset:{entries:[],bytes:new Map()} as never,language:"en",...measurement?{measurement}:{},notice:()=>{}});
 return {sent,reads};
};

test("a measurement pass sends one cut, taken at its start, for every file; a gate leaves each file its newest cut",async()=>{
 const cut={"g1-server":{segment:1,bytes:1}};
 expect(await run(true)).toEqual({sent:[cut,cut,cut],reads:1});
 expect(await run(false)).toEqual({sent:[undefined,undefined,undefined],reads:0});
});

test("a file no worker has the tool for stays unverified in a measurement, so this machine does not run it, and the other files keep their verdicts; a gate leaves that file open for this machine",async()=>{
 const offload=(async(input:{file:string})=>input.file==="a.test.ts"?{kind:"unmet",origin:"g1-m16",unmet:[{kind:"managed",id:"bazel"}],missingTool:"bazel",detail:"x"}:{kind:"done",origin:"g1-m09",exitCode:0,seconds:1,stderr:"",streamed:false,result:{files:[{file:input.file,status:"passed"}]}}) as never;
 const port=landRemoteFleetV1("/root",{},{offload,cut:async()=>undefined},readLandPolicyV1());
 const request={gate:{kind:"tests" as const,paths:["a.test.ts","b.test.ts"]},changeset:{entries:[],bytes:new Map()} as never,language:"en" as const,notice:()=>{}};
 expect(await port({...request,measurement:true})).toMatchObject({kind:"verdict",passed:false,failures:[],notVerified:[{file:"a.test.ts",missing:"tool bazel"}]});
 expect(await port(request)).toMatchObject({kind:"partial",open:[{file:"a.test.ts",reason:"no-capable-worker"}]});
});
