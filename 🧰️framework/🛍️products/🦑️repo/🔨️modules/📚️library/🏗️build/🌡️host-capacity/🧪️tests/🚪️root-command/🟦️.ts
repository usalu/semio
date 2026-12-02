/** 🚪️ Contract: a root command (`repo ./📜️script.ts dev playground ...`) holds a grant of the machine-wide gate, labelled with the command, for its whole life and gives it back when the body ends or fails, so the cargo and tool children below it are not a tree without a grant; a command that already runs under a grant, or a host with the gate off, asks for nothing.
 * @see ../../🟦️.ts `withRootCommandCapacityV1` */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,readFileSync,readdirSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {readHostCapacityPolicyV1,type HostSampleV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import buildPolicy from "../../../🔣️policy.json" with {type:"json"};
import {withRootCommandCapacityV1} from "../../🟦️.ts";

const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"rootcmd-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const policy=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,wait:{...buildPolicy.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0}});
const host=(availableMegabytes:number):HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:100,openFilesMaximum:245760,attachedImages:0});
const grants=(directory:string)=>{try{return readdirSync(join(directory,"grants")).filter(name=>name.endsWith(".json")).map(name=>JSON.parse(readFileSync(join(directory,"grants",name),"utf8")));}catch{return[];}};

test("the command holds a labelled grant of this process while its body runs and releases it after, also when the body fails",async()=>{
 const directory=fresh(),environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory,LANG:"en_US.UTF-8"} as NodeJS.ProcessEnv,sample=async()=>({host:host(9000),swappedOutMegabytes:0});
 let inside:{label?:string;pid:number;operation:string}[]=[];
 await withRootCommandCapacityV1("root:dev playground gis3d",async()=>{inside=grants(directory).map(row=>({label:row.label,pid:row.pid,operation:row.operation}));},{environment,directory,policy,write:()=>undefined,sample});
 expect(inside.length).toBe(1);expect(inside[0]!.pid).toBe(process.pid);expect(inside[0]!.operation).toBe("command");
 expect(grants(directory).length).toBe(0);
 await expect(withRootCommandCapacityV1("root:dev x",async()=>{throw new Error("body failed");},{environment,directory,policy,write:()=>undefined,sample})).rejects.toThrow("body failed");
 expect(grants(directory).length).toBe(0);
});

test("a command under a grant of its own and a host with the gate off ask for nothing",async()=>{
 const directory=fresh(),sample=async()=>({host:host(9000),swappedOutMegabytes:0});
 for(const environment of [{SEMIO_HOST_CAPACITY_DIRECTORY:directory,SEMIO_HOST_CAPACITY_GRANT:"AbCdEfGh12345678",LANG:"en_US.UTF-8"},{SEMIO_HOST_CAPACITY_DIRECTORY:directory,SEMIO_HOST_CAPACITY:"off",LANG:"en_US.UTF-8"}] as NodeJS.ProcessEnv[]){
  let inside=-1;
  await withRootCommandCapacityV1("root:dev playground",async()=>{inside=grants(directory).length;},{environment,directory,policy,write:()=>undefined,sample});
  expect(inside).toBe(0);
 }
});
