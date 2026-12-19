import {TEST_WARDEN_INPUT_V1} from "../🎛️policy/🟦️.ts";
/** 🧹️ Contract: the warden loop ends a leaking relaunchable system service of its own user at guard level through its port and the signal guard: the end is in the warden state (validated by the state schema, `relaunched`) and in bilingual lines, a calm host and a machine without the port never signal anything.
 * @see ../../../🧹️relaunchable-services/🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {HOST_WARDEN_POLICY_V1,isHostWardenV1,type HostWardenHostV1,type HostWardenRowV1} from "../../🟦️.ts";
import {runHostWardenLoopV1} from "../../🔁️loop/🟦️.ts";
import {sendGuardedSignalV1} from "../../../../../🪓️termination/🚦️guard/🟦️.ts";
import {RELAUNCHABLE_SERVICE_POLICY_V1 as POLICY} from "../../../🧹️relaunchable-services/🟦️.ts";

const EXE=POLICY.services[0]!.executable;
const base:HostWardenHostV1={totalMegabytes:16384,availableMegabytes:3666,swapUsedMegabytes:8717,swapOutMegabytesPerSecond:0,compressedMegabytes:7143,pressure:"warn",swapFreeMegabytes:498,swapVolumeFreeMegabytes:null};
const rows:readonly HostWardenRowV1[]=[{pid:1,parent:0,group:0,memoryKilobytes:9000,stopped:false,elapsedSeconds:600,start:"s1",command:"/sbin/launchd"},{pid:35340,parent:1,group:35340,memoryKilobytes:27772*1024,stopped:false,elapsedSeconds:600,start:"s2",command:EXE}];

const run=async(options:Readonly<{services:boolean;mode?:"observe"|"enforce";host?:HostWardenHostV1;uid?:number}>)=>{
 const root=mkdtempSync(join(tmpdir(),"warden-services-")),directory=join(root,"warden"),lines:string[]=[],sent:string[]=[];let clock=1_800_000_000_000;
 mkdirSync(directory,{recursive:true});
 try{
  const table=[{pid:35340,parent:1,group:35340,start:1_799_999_000_000,uid:options.uid??501}];
  await runHostWardenLoopV1({...TEST_WARDEN_INPUT_V1,maxTicks:2,code:"services",workspaces:["/work/semio"],grants:()=>[],waiters:()=>[],policy:{...HOST_WARDEN_POLICY_V1,idleMilliseconds:3_600_000},
   ports:{directory,now:()=>clock,write:line=>{lines.push(line);},mode:()=>options.mode??"enforce",signal:()=>undefined,table:async()=>rows,sample:async()=>options.host??base,sleep:async milliseconds=>{clock+=milliseconds;await Bun.sleep(0);},
    ...options.services?{services:{table:()=>table,uid:()=>501,send:(request,reason)=>sendGuardedSignalV1(request,reason,{table:()=>table,self:()=>({pid:50,uid:501,ancestors:[40]}),send:(target,signal)=>{sent.push(`${signal}:${target}`);},journal:()=>undefined,report:line=>{lines.push(line);}})}}:{}}});
  return {state:JSON.parse(readFileSync(join(directory,HOST_WARDEN_POLICY_V1.stateFile),"utf8")) as Record<string,unknown>,lines,sent};
 }finally{rmSync(root,{recursive:true,force:true});}
};

test("the leaking decoder service is ended at guard level, recorded in the state and noticed in both languages",async()=>{
 const {state,lines,sent}=await run({services:true,host:{...base,availableMegabytes:1000}});
 expect(isHostWardenV1("State",state)).toBe(true);
 expect(sent).toEqual(["SIGTERM:35340"]);
 expect((state.relaunched as {outcome:string;megabytes:number}[]).map(row=>[row.outcome,row.megabytes])).toEqual([["SIGTERM",27772]]);
 expect(lines.some(line=>line.startsWith("[warden] Relaunchable service VTDecoderXPCService (pid 35340)"))).toBe(true);
 expect(lines.some(line=>line.startsWith("[warden] Neustartbarer Dienst VTDecoderXPCService (Pid 35340)"))).toBe(true);
});

test("observe mode, another user and a machine without the port never signal and leave a state that validates",async()=>{
 for(const options of[{services:true,mode:"observe" as const},{services:true,uid:0},{services:false}]){
  const {state,sent}=await run(options);
  expect(sent).toEqual([]);expect(isHostWardenV1("State",state)).toBe(true);
  if(!options.services||options.uid===0)expect(state.relaunched).toBeUndefined();
 }
});
