import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {afterAll,expect,test} from "bun:test";
import {startRemoteCacheServerV1,type RemoteCacheServerV1} from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🖥️server/🟦️.ts";
import {acquireUnitClaimV1,tryClaimV1} from "../g7/🟦️.ts";
import {createFleetClientV1,readFleetSettingsV1} from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📡️client/🟦️.ts";
import {obtainFleetUnitV1,rememberCostV1,type FleetUnitV1} from "../g11/🟦️.ts";
import {UNIT_WAIT_POLICY_V1,machineWaitLimitsV1,unitWaitDecisionV1,unitWaitHolderV1,unitWaitTextV1,type WaitInputV1} from "../g4/🟦️.ts";
import corpus from "./🔣️.json";

const here=fileURLToPath(new URL(".",import.meta.url));
const python=(()=>{for(const name of ["python3","python"]){const run=spawnSync(name,["--version"]);if(run.status===0)return name;}return undefined;})();
const scratch:string[]=[],servers:RemoteCacheServerV1[]=[];
const directory=(label:string)=>{const path=realpathSync(mkdtempSync(join(tmpdir(),"wait-"+label+"-")));scratch.push(path);return path;};
afterAll(async()=>{for(const server of servers)await server.stop().catch(()=>{});for(const path of scratch)rmSync(path,{recursive:true,force:true});});

const fakeClock=()=>{let at=Date.now()+10_000;return{now:()=>at,wait:async(milliseconds:number)=>{at+=Math.max(milliseconds,1000);},advance:(milliseconds:number)=>{at+=milliseconds;}};};

test("the decision of every corpus case equals the independent Python oracle",()=>{
 const actual=corpus.cases.map(row=>unitWaitDecisionV1(row.input as WaitInputV1));
 expect(actual.filter(row=>row.action==="wait").length).toBeGreaterThan(5);
 expect(actual.filter(row=>row.reason==="holder-slower-than-own").length).toBeGreaterThan(1);
 if(python===undefined)return;
 const run=spawnSync(python,["-I",join(here,"🐍️.py"),join(here,"🔣️.json"),join(here,"../g6/🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(actual).toEqual(JSON.parse(run.stdout));
});

test("a lane waits for a live holder, names it, and compiles itself once the bound is spent",async()=>{
 const locks=directory("live");
 const holder=tryClaimV1(locks,"unit-a","p1 serde");
 expect(holder).toBeDefined();
 const clock=fakeClock(),seen:Array<{waitedMs:number;pid?:number}>=[],decided:number[]=[];
 const claim=await acquireUnitClaimV1(locks,"unit-a",{note:"p2 serde",progressMs:UNIT_WAIT_POLICY_V1.progressMilliseconds,world:clock,
  decide:waitedMs=>{decided.push(waitedMs);return unitWaitDecisionV1({waitedMs,ownCostMs:10_000,expectedMs:10_000,limits:machineWaitLimitsV1});},
  onWait:(waitedMs,who)=>seen.push({waitedMs,...who===undefined?{}:{pid:who.pid}})});
 expect(claim).toBeUndefined();
 expect(Math.max(...decided)).toBeGreaterThanOrEqual(machineWaitLimitsV1.minimumMilliseconds);
 expect(Math.max(...decided)).toBeLessThan(machineWaitLimitsV1.minimumMilliseconds+5000);
 expect(seen.length).toBeGreaterThanOrEqual(Math.floor(machineWaitLimitsV1.minimumMilliseconds/UNIT_WAIT_POLICY_V1.progressMilliseconds));
 expect(seen.every(row=>row.pid===process.pid)).toBe(true);
 holder!.release();
});

test("a lane takes the stored result's turn as soon as the holder releases, after exactly the waits it slept",async()=>{
 const locks=directory("release"),holder=tryClaimV1(locks,"unit-b")!,clock=fakeClock();let sleeps=0;
 const claim=await acquireUnitClaimV1(locks,"unit-b",{world:{now:clock.now,wait:async milliseconds=>{sleeps++;await clock.wait(milliseconds);if(sleeps===3)holder.release();}},decide:waitedMs=>unitWaitDecisionV1({waitedMs,limits:machineWaitLimitsV1})});
 expect(claim).toBeDefined();
 expect(sleeps).toBe(3);
 expect(claim!.waitedMs).toBeGreaterThanOrEqual(3000);
 claim!.release();
});

test("a claim whose holder died is reclaimed at once without any wait",async()=>{
 const locks=directory("dead");mkdirSync(locks,{recursive:true});
 const file=join(locks,"unit-c.lock"),past=new Date(Date.now()-60_000);
 writeFileSync(file,JSON.stringify({pid:2147483000,startMs:1000,token:"dead",atMs:past.getTime(),command:"rustc",note:"p9 serde"}));utimesSync(file,past,past);
 const clock=fakeClock();let sleeps=0;
 const claim=await acquireUnitClaimV1(locks,"unit-c",{world:{now:clock.now,wait:async()=>{sleeps++;}},decide:waitedMs=>unitWaitDecisionV1({waitedMs,limits:machineWaitLimitsV1})});
 expect(claim).toBeDefined();
 expect(sleeps).toBe(0);
 claim!.release();
});

test("the holder is named for people with its process, lane and time, and the line is in both languages",()=>{
 expect(unitWaitHolderV1({pid:42,atMs:1000,note:"p2 serde"},31_000)).toBe("pid 42 (p2 serde) since 30 s");
 expect(unitWaitHolderV1(undefined,0)).toBe("a peer lane");
 const line=unitWaitTextV1("waiting",{crate:"serde",holder:"pid 42",seconds:15,bound:120});
 const [en,de]=line.split(" / ");
 expect(en).toContain("waiting for pid 42");
 expect(de).toContain("wartet auf pid 42");
 expect(line).not.toContain("{");
});

async function serve():Promise<RemoteCacheServerV1>{
 const server=await startRemoteCacheServerV1({directory:directory("srv"),host:"127.0.0.1",port:0,maximumBytes:2**28,maximumEntryBytes:2**24,maximumAgeDays:30,defaultInstance:"main",tokens:{write:"w-token"}});
 servers.push(server);return server;
}
function unitOn(server:{url:string},state:string,key:string,owner:string):FleetUnitV1{
 const settings=readFleetSettingsV1(state,{SEMIO_REMOTE_CACHE_ENDPOINT:server.url,SEMIO_REMOTE_CACHE_INSTANCE:"main",SEMIO_REMOTE_CACHE_ACCESS:"read-write",SEMIO_REMOTE_CACHE_TOKEN:"w-token"})!,client=createFleetClientV1(settings);
 return {client,root:settings.stateDirectory,environment:{},localKey:"1".repeat(64),key,slot:"2".repeat(64),slotParts:[],crate:"fake",platform:{version:1,os:"darwin",arch:"arm64",host:"h",rustc:"3".repeat(64),toolchain:"",linker:"",cpu:""},roots:[],cwd:"/w",workspace:undefined,laneRoot:undefined,owner,expected:[]};
}

test("a machine that compiles the unit faster than the holder expects to finish does not wait for it",async()=>{
 const server=await serve(),key="a".repeat(64),holder=unitOn(server,directory("h1"),key,"holder:1:aa"),waiter=unitOn(server,directory("w1"),key,"waiter:2:bb");
 expect((await holder.client.claim(key,holder.owner,60_000,300_000)).state).toBe("granted");
 rememberCostV1(waiter,100_000);
 const events:string[]=[],started=Date.now(),decision=await obtainFleetUnitV1(waiter,(kind,_ms,_waited,reason)=>{events.push(kind+":"+(reason??""));},{});
 expect(decision).toMatchObject({outcome:"compile",reason:"holder-slower"});
 expect(Date.now()-started).toBeLessThan(5000);
 expect(events.some(row=>row.startsWith("remote-wait:holder-slower-than-own"))).toBe(true);
});

test("a machine whose own compile is slower than the holder's expected finish waits for the holder, bounded",async()=>{
 const server=await serve(),key="b".repeat(64),holder=unitOn(server,directory("h2"),key,"holder:3:cc"),waiter=unitOn(server,directory("w2"),key,"waiter:4:dd");
 expect((await holder.client.claim(key,holder.owner,60_000,40_000)).state).toBe("granted");
 rememberCostV1(waiter,100_000);
 const started=Date.now(),decision=await obtainFleetUnitV1(waiter,()=>undefined,{maximumWaitMilliseconds:400,minimumWaitMilliseconds:100,waitFactor:1});
 expect(decision).toMatchObject({outcome:"compile",reason:"holder-slow"});
 expect(Date.now()-started).toBeGreaterThanOrEqual(350);
});
