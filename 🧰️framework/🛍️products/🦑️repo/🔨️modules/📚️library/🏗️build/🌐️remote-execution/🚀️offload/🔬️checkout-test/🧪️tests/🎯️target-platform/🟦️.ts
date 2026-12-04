import {expect,test} from "bun:test";
import {createRequire} from "node:module";
import {dirname} from "node:path";
import {fileURLToPath} from "node:url";
import {checkoutExecutionHostV1,checkoutExecutionPlatformIsV1,checkoutReadyPlatformV1} from "../../📐️policy/🟦️.ts";
import {offloadCheckoutTestV1} from "../../🔌️client/🟦️.ts";
import {runRemoteOperationV1} from "../../../🛰️remote-operation/🔌️client/🟦️.ts";
import {remoteRunArgumentsV1} from "../../../🛰️remote-operation/⌨️command/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import rows from "./🔣️.json" with {type:"json"};

const require=createRequire(import.meta.url),Ajv=require("ajv");
const cwd=dirname(fileURLToPath(import.meta.url));

test("the target platform maps the neutral fixture and draft-07 enum",()=>{
 const valid=new Ajv().compile(schema.definitions.ExecutionPlatform);
 for(const row of rows){
  const platform=row.platform;
  expect(checkoutExecutionPlatformIsV1(platform)).toBe(valid(platform));
  if(checkoutExecutionPlatformIsV1(platform)&&"os" in row&&typeof row.os==="string"&&typeof row.arch==="string")
   expect(checkoutExecutionHostV1(platform)).toEqual([{name:"Arch",value:row.arch},{name:"OSFamily",value:row.os}]);
 }
 expect(checkoutReadyPlatformV1("win32-x64","windows")).toBe(true);
 expect(checkoutReadyPlatformV1("win32-x64","win32-arm64")).toBe(false);
 expect(checkoutReadyPlatformV1("win32-x64","linux")).toBe(false);
 expect(remoteRunArgumentsV1(["run","--on","windows-fixture","--platform=win32-x64","doctor"]).platform).toBe("win32-x64");
 expect(()=>remoteRunArgumentsV1(["run","--on","windows-fixture","--platform=windows-amd64","doctor"])).toThrow();
});

test("a named Windows action uses Windows properties and never a requester platform or peer",async()=>{
 const observations:{platform?:string;origin?:string;signal?:AbortSignal;properties?:Record<string,string>}[]=[];
 const target=rows.find(row=>"pinned" in row)!;
 const controller=new AbortController();
 const ports={
  replica:{origin:"requester",async cut(){return {requester:{segment:1,bytes:1}};},async ready(){return{ready:true,detail:""};},digest(){return "1".repeat(64);},
   async peers(platform?:string,signal?:AbortSignal,origin?:string){observations.push({platform,signal,origin});return platform===target.platform&&origin===target.pinned?[target.pinned]:[];}},
  async openSession(){return {endpoint:"http://fixture",content:{} as never,instance:"main",token:undefined,executionToken:undefined,workspace:undefined};},
  async ship({platform}:Parameters<NonNullable<NonNullable<Parameters<typeof offloadCheckoutTestV1>[0]["ports"]>["ship"]>>[0]){
   observations.at(-1)!.properties=Object.fromEntries(platform.map(row=>[row.name,row.value]));
   return {declined:"infrastructure" as const,detail:"fixture"};
  },
 };
 const basis={root:cwd,memoRoot:cwd,environment:{},language:"en" as const,signal:controller.signal,ports};
 await offloadCheckoutTestV1({...basis,file:"fixture.test.ts",budgetSeconds:1,target:{platform:"win32-x64",worker:target.pinned}});
 await runRemoteOperationV1({...basis,id:"doctor",arguments:{},target:{kind:"worker",name:target.pinned},platform:"win32-x64",budget:{seconds:1,memoryMegabytes:1}});
 expect(observations).toHaveLength(2);
 for(const observation of observations){
  expect(observation.platform).toBe(target.platform);
  expect(observation.origin).toBe(target.pinned);
  expect(observation.signal).toBe(controller.signal);
  expect(observation.properties).toMatchObject({Arch:"amd64",OSFamily:"windows","semio-pin":target.pinned});
 }
 const refused=await offloadCheckoutTestV1({...basis,file:"fixture.test.ts",budgetSeconds:1,target:{platform:"win32-x64",worker:target.refused}});
 expect(refused).toMatchObject({kind:"local",reason:"no-idle-machine"});
 expect(observations.at(-1)?.origin).toBe(target.refused);
 expect(observations.at(-1)?.properties).toBeUndefined();
});
