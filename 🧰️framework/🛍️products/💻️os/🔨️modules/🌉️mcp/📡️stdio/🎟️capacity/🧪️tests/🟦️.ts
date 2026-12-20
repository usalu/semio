/** 🎟️ Contract: a build of the MCP launcher runs under a retained capacity grant held by the launcher process, so the host warden never meets it unadmitted.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {unadmittedWardenRootsV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts";
import {mcpBuildChildEnvironmentV1,withMcpBuildCapacityV1,type McpBuildGateV1} from "../🟦️.ts";

const row=(pid:number,parent:number,command:string)=>({pid,parent,group:pid,memoryKilobytes:300000,stopped:false,elapsedSeconds:60,start:"Sun Nov 29 15:01:00 2026",command});

test("a launcher build holds a retained grant, carries it in the environment and is read as admitted by the warden",async()=>{
 const seen:{operation?:string;retain?:boolean;label?:string;signalLinked?:boolean;duringGrant?:string}={};
 const abort=new AbortController(),environment:NodeJS.ProcessEnv={};
 const gate:McpBuildGateV1=async(options,body)=>{
  seen.operation=options.request.operation;seen.retain=options.request.retainReservation;seen.label=options.request.label;seen.signalLinked=options.control.signal===abort.signal;
  return body({id:"grant1",jobs:1,cpu:1,reservedMegabytes:1024,plan:{} as never,inherited:false,adopted:false,bypassed:false,environment:{SEMIO_HOST_GRANT:"grant1"}});
 };
 const value=await withMcpBuildCapacityV1("mcp build",abort.signal,()=>{},async admitted=>{seen.duringGrant=admitted.SEMIO_HOST_GRANT;expect(environment.SEMIO_HOST_GRANT).toBeUndefined();return 7;},{gate,environment,directory:"/nonexistent"});
 expect(value).toBe(7);
 expect(seen).toEqual({operation:"command",retain:true,label:"mcp build",signalLinked:true,duringGrant:"grant1"});
 expect(environment.SEMIO_HOST_GRANT).toBeUndefined();
 const launcher=process.pid,rows=[row(1,0,"/sbin/launchd"),row(launcher,1,"bun repo dev mcp stdio os"),row(launcher+1,launcher,"bun preparation script.ts"),row(launcher+2,launcher+1,"cargo fetch")];
 const subjects=[{pid:launcher+2,admission:300,parent:launcher+1}] as never;
 expect(unadmittedWardenRootsV1(rows as never,subjects,[],[],[]).map(s=>s.pid)).toEqual([launcher+2]);
 expect(unadmittedWardenRootsV1(rows as never,subjects,[{pid:launcher}],[],[]).map(s=>s.pid)).toEqual([]);
});

test("a cancelled wait never starts the build and builds run one at a time",async()=>{
 const abort=new AbortController();abort.abort(Error("stop"));
 let ran=false;
 await expect(withMcpBuildCapacityV1("x",abort.signal,()=>{},async()=>{ran=true;})).rejects.toThrow("stop");
 expect(ran).toBe(false);
 const order:string[]=[],gate:McpBuildGateV1=(_,body)=>body({id:"g",jobs:1,cpu:1,reservedMegabytes:1,plan:{} as never,inherited:false,adopted:false,bypassed:false,environment:{}});
 const go=(name:string)=>withMcpBuildCapacityV1(name,new AbortController().signal,()=>{},async()=>{order.push(name+":in");await new Promise(done=>setTimeout(done,5));order.push(name+":out");},{gate,environment:{}});
 await Promise.all([go("a"),go("b")]);
 expect(order).toEqual(["a:in","a:out","b:in","b:out"]);
});

test("a build child that is a repo run of its own never inherits a held grant",()=>{
 const held={SEMIO_HOST_CAPACITY_GRANT:"g",SEMIO_HOST_CAPACITY_PLAN:"{}",SEMIO_HOST_CAPACITY_PHASE_MARKS:"on",SEMIO_HOST_CAPACITY_HANDOVER:"h"};
 expect(mcpBuildChildEnvironmentV1({...held,PATH:"/bin",SEMIO_HOST_CAPACITY_DIRECTORY:"/d"})).toEqual({PATH:"/bin",SEMIO_HOST_CAPACITY_DIRECTORY:"/d"});
});
