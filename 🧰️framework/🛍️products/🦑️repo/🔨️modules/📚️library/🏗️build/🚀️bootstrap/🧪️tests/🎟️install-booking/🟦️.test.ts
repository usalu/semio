/** 🎟️ Contract: an installation of the dependencies runs under a memory booking of its own operation, waits for it before it touches anything, and the command that installs really hands that installer over.
 * @see ../../🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {EventEmitter} from "node:events";
import {mkdtempSync,readFileSync,readdirSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {setTimeout as sleep} from "node:timers/promises";
import * as bootstrap from "../../🟦️.ts";
import {createCapacityControlV1} from "../../../🌡️host-capacity/🎛️control/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1,withBuildCapacityV1} from "../../../🌡️host-capacity/🟦️.ts";
import type {HostGrantV1,HostSampleV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts";

const roots:string[]=[],gate=()=>{const root=mkdtempSync(join(tmpdir(),"install-booking-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const host=(availableMegabytes:number):HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null});
const policy={...BUILD_HOST_CAPACITY_POLICY_V1,operations:BUILD_HOST_CAPACITY_POLICY_V1.operations.map(({prerequisite:_,...row})=>row),wait:{...BUILD_HOST_CAPACITY_POLICY_V1.wait,pollMilliseconds:10}} as typeof BUILD_HOST_CAPACITY_POLICY_V1;
const grants=(directory:string):HostGrantV1[]=>{try{return readdirSync(join(directory,"grants")).filter(name=>name.endsWith(".json")).map(name=>JSON.parse(readFileSync(join(directory,"grants",name),"utf8")) as HostGrantV1);}catch{return[];}};
const queue=(directory:string):string[]=>{try{return readdirSync(join(directory,"queue"));}catch{return[];}};
const portsOf=(directory:string,available:()=>number)=>({directory,policy,sample:async()=>({host:host(available()),swappedOutMegabytes:0}),write:()=>undefined});
const run=(directory:string,available:()=>number,body:()=>Promise<void>,environment:NodeJS.ProcessEnv={LANG:"en_US.UTF-8"})=>{
 const control=createCapacityControlV1(new EventEmitter() as never);
 return bootstrap.bookedBuildEnvironmentInstallerV1(body,portsOf(directory,available),environment)(process.cwd(),{} as never,control.control).finally(()=>{control.dispose();});
};

test("every name the dependency command takes from this module exists, as SQLite finds it in the list of its exports",()=>{
 const command=readFileSync(join(import.meta.dir,"..","..","..","⌨️command","📦️dependencies","🟦️.ts"),"utf8"),taken=[...command.matchAll(/\{([^{}]+)\}=await import\("[^"]*🚀️bootstrap\/🟦️\.ts"\)/gu)].flatMap(match=>match[1]!.split(",").map(name=>name.split(":")[0]!.trim()));
 expect(taken).toContain("capacityBuildEnvironmentInstallerV1");
 using db=new Database(":memory:");
 const missing=db.query("select value from json_each(?1) where value not in (select value from json_each(?2))").all(JSON.stringify(taken),JSON.stringify(Object.keys(bootstrap)));
 expect(missing).toEqual([]);
});

test("while the installation runs its booking stands in the gate, and it is gone afterwards",async()=>{
 const directory=gate();let during:HostGrantV1[]=[];
 await run(directory,()=>12000,async()=>{during=grants(directory);});
 const declared=policy.operations.find(row=>row.name==="dependencies")!;
 expect(during.map(row=>row.operation)).toEqual(["dependencies"]);
 expect(during[0]!.reservedMegabytes).toBeGreaterThanOrEqual(declared.minimumMegabytes!);
 expect(grants(directory)).toEqual([]);
},30000);

test("without room the installation has not begun, and it begins by itself when there is room",async()=>{
 const directory=gate();let available=2600,began=false;
 const installing=run(directory,()=>available,async()=>{began=true;});
 for(let turn=0;turn<300&&queue(directory).length===0;turn++)await sleep(10);
 await sleep(400);
 expect(began).toBe(false);expect(grants(directory)).toEqual([]);
 available=12000;await installing;
 expect(began).toBe(true);
},30000);

for(const [name,args,least] of [["a build that holds most of the room",["run","@x/y:build","--parallel=2"],1000],["a check that holds less than the installation needs",["command","format"],1]] as const)test(`inside ${name} the installation runs under the booking of its parent and never waits for it`,async()=>{
 const directory=gate(),environment:NodeJS.ProcessEnv={LANG:"en_US.UTF-8"};let available=12000,seen:Readonly<{parents:number;during:HostGrantV1[];waiting:number}>|undefined;
 const begun=Date.now();
 await withBuildCapacityV1([...args],environment,async outer=>{
  expect(outer.handle?.reservedMegabytes??0).toBeGreaterThanOrEqual(least);expect(environment.SEMIO_HOST_CAPACITY_GRANT).toBe(outer.handle!.id);
  available=2500;const parents=grants(directory).length;
  await run(directory,()=>available,async()=>{seen={parents,during:grants(directory),waiting:queue(directory).length};},{...environment});
 },portsOf(directory,()=>available) as never);
 expect(seen,"the installation ran").toBeDefined();
 expect(seen!.during).toHaveLength(seen!.parents);expect(seen!.waiting).toBe(0);
 expect(Date.now()-begun,"it did not wait").toBeLessThan(10000);
 expect(grants(directory)).toEqual([]);
},30000);

test("a booking named in the environment that no longer exists is no parent: the installation asks for its own",async()=>{
 const directory=gate();let during:HostGrantV1[]=[];
 await run(directory,()=>12000,async()=>{during=grants(directory);},{LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_GRANT:"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"});
 expect(during.map(row=>row.operation)).toEqual(["dependencies"]);
},30000);
