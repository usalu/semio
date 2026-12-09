import {TEST_WARDEN_INPUT_V1} from "../🎛️policy/🟦️.ts";
/** 🩻️ Contract: the warden loop watches the system daemons through its port: a runaway Spotlight store shows in the warden state (validated by the state schema) and in its bilingual lines with the restart command, a calm one leaves the state without `daemons`, and a machine without the port never reads them.
 * @see ../../../🩻️system-daemons/🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {HOST_WARDEN_POLICY_V1,isHostWardenV1,type HostWardenHostV1,type HostWardenRowV1} from "../../🟦️.ts";
import {runHostWardenLoopV1} from "../../🔁️loop/🟦️.ts";
import type {SystemDaemonV1} from "../../../🩻️system-daemons/🟦️.ts";

const host:HostWardenHostV1={totalMegabytes:32768,availableMegabytes:4000,swapUsedMegabytes:59000,swapOutMegabytesPerSecond:0,compressedMegabytes:9000,pressure:"warn",swapFreeMegabytes:1700,swapVolumeFreeMegabytes:null};
const rows:readonly HostWardenRowV1[]=[{pid:1,parent:0,group:0,memoryKilobytes:9000,stopped:false,elapsedSeconds:600,start:"s1",command:"/sbin/launchd"},{pid:10,parent:1,group:1,memoryKilobytes:300000,stopped:false,elapsedSeconds:600,start:"s10",command:"/work/semio/.cache/b/t/m/bun/h0/bun test a.test.ts"}];

const run=async(daemons:readonly SystemDaemonV1[]|undefined,mode:"observe"|"enforce"="enforce"):Promise<Readonly<{state:Record<string,unknown>;lines:string[];reads:number;restarts:number}>>=>{
 const base=mkdtempSync(join(tmpdir(),"warden-daemons-")),directory=join(base,"warden"),lines:string[]=[];let clock=1_800_000_000_000,reads=0,restarts=0;
 mkdirSync(directory,{recursive:true});
 try{
  await runHostWardenLoopV1({...TEST_WARDEN_INPUT_V1,maxTicks:3,code:"daemons",workspaces:["/work/semio"],grants:()=>[],waiters:()=>[],policy:{...HOST_WARDEN_POLICY_V1,idleMilliseconds:3_600_000},
   ports:{directory,now:()=>clock,write:line=>{lines.push(line);},mode:()=>mode,signal:()=>undefined,table:async()=>rows,sample:async()=>host,sleep:async milliseconds=>{clock+=milliseconds;await Bun.sleep(0);},
    ...daemons===undefined?{}:{daemons:{read:async()=>{reads++;return {rows:daemons};},restart:async()=>{restarts++;return false;}}}}});
  return {state:JSON.parse(readFileSync(join(directory,HOST_WARDEN_POLICY_V1.stateFile),"utf8")),lines,reads,restarts};
 }finally{rmSync(base,{recursive:true,force:true});}
};

test("a runaway Spotlight store is in the warden state and its lines name the restart command in both languages",async()=>{
 const big:SystemDaemonV1={pid:34110,megabytes:279552,name:"mds_stores"},{state,lines,reads}=await run([big,{pid:31607,megabytes:6,name:"fseventsd"},{pid:77,megabytes:90000,name:"bun"}]);
 expect(isHostWardenV1("State",state)).toBe(true);
 expect(state.daemons).toEqual([{...big,restart:"refused"}]);
 expect(reads).toBe(1);
 expect(lines.filter(line=>line.includes("sudo killall mds_stores")).length).toBe(4);
 expect(lines.some(line=>line.startsWith("[warden] Systemdienst mds_stores"))).toBe(true);
});

test("calm daemons leave the state without them and a machine without the port never reads them",async()=>{
 const calm=await run([{pid:31607,megabytes:6,name:"fseventsd"}]);
 expect(calm.state.daemons).toBeUndefined();expect(calm.reads).toBe(1);
 const none=await run(undefined);
 expect(none.state.daemons).toBeUndefined();
});

test("an observing warden reports a runaway daemon but never tries to restart it",async()=>{
 const big:SystemDaemonV1={pid:31607,megabytes:58368,name:"fseventsd"},{state,lines,restarts}=await run([big],"observe");
 expect(state.daemons).toEqual([big]);expect(restarts).toBe(0);
 expect(lines.filter(line=>line.includes("sudo killall fseventsd")).length).toBe(2);
 expect(lines.some(line=>line.includes("visudo"))).toBe(false);
});
