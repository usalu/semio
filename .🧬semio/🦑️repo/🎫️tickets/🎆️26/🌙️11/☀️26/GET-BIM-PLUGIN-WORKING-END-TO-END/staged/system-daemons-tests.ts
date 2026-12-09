/** 🧪️ Contract: `top` text is read into whole-megabyte footprints, the watched daemons at or above the bound are runaway, and the watch reads once per interval, restarts where allowed (once per cooldown) and otherwise reports the restart command once. Oracles: Ajv for the fixture shape, the Python oracle for every case, and on a Mac the native `proc_pid_rusage` footprint of this process for the live `top` reading.
 * @see ./🧫️fixtures/🔣️.json
 * @see ../🧬️schema/🔣️.json */
import{expect,test}from"bun:test";
import Ajv from"ajv";
import{join}from"node:path";
import{SYSTEM_DAEMON_POLICY_V1 as P,createSystemDaemonWatchV1,formatSystemDaemonV1,parseTopFootprintsV1,runawaySystemDaemonsV1,systemDaemonPortV1,type SystemDaemonV1}from"../🟦️.ts";
import{systemDarwinFootprintPortV1}from"../../🍏️native-footprint/🟦️.ts";
import schema from"../🧬️schema/🔣️.json";
import fixture from"./🧫️fixtures/🔣️.json";

const ajv=new Ajv({strict:true,allowUnionTypes:true});ajv.addSchema({...schema,$id:"daemons"});

test("the fixture matches the schema and every case reads and selects as stated, the same as the Python oracle",()=>{
 expect(ajv.validate({$ref:"daemons#/definitions/Fixture"},fixture),JSON.stringify(ajv.errors)).toBe(true);
 for(const item of fixture.top)expect(parseTopFootprintsV1(item.text),item.name).toEqual(item.rows);
 for(const item of fixture.runaway)expect(runawaySystemDaemonsV1(item.rows),item.name).toEqual(item.runaway);
 const oracle=Bun.spawnSync(["python3",join(import.meta.dirname,"🐍️.py")],{stdout:"pipe",stderr:"pipe"});
 expect(oracle.exitCode,oracle.stdout.toString()+oracle.stderr.toString()).toBe(0);
});

const big:SystemDaemonV1={pid:34110,megabytes:279552,name:"mds_stores"};
const fake=(rows:readonly SystemDaemonV1[],allowed:boolean)=>{
 const calls={reads:0,restarts:[] as string[]};
 return {calls,port:{read:async()=>{calls.reads++;return {rows};},restart:async(name:string)=>{calls.restarts.push(name);return allowed;}}};
};

test("without permission the watch reports the runaway and the restart command once, reads at most once per interval and forgets a pid that calmed down",async()=>{
 const lines:string[]=[],rows:SystemDaemonV1[]=[big],{calls,port}=fake(rows,false),watch=createSystemDaemonWatchV1(port,line=>{lines.push(line);});
 await watch.tick(0);await watch.tick(P.intervalMilliseconds-1);
 expect(calls.reads).toBe(1);expect(watch.latest()).toEqual([big]);
 expect(lines).toEqual([formatSystemDaemonV1("en","runaway",big),formatSystemDaemonV1("de","runaway",big),formatSystemDaemonV1("en","refused",big),formatSystemDaemonV1("de","refused",big)]);expect(lines[0]).toContain("sudo killall mds_stores");expect(lines.some(line=>line.includes("visudo"))).toBe(true);
 expect(watch.refused(big.name)).toBe(true);expect(watch.refused("mds")).toBe(false);
 await watch.tick(P.intervalMilliseconds);
 expect(calls.reads).toBe(2);expect(lines.length).toBe(4);
 rows.length=0;await watch.tick(2*P.intervalMilliseconds);expect(watch.latest()).toEqual([]);
 rows.push(big);await watch.tick(3*P.intervalMilliseconds);expect(lines.length).toBe(6);expect(lines[4]).toContain("34110");
});

test("with permission the watch restarts a runaway daemon and leaves it alone for the cooldown",async()=>{
 const lines:string[]=[],{calls,port}=fake([big],true),watch=createSystemDaemonWatchV1(port,line=>{lines.push(line);});
 await watch.tick(0);
 expect(calls.restarts).toEqual(["mds_stores"]);expect(lines).toEqual([formatSystemDaemonV1("en","restarted",big),formatSystemDaemonV1("de","restarted",big)]);
 await watch.tick(P.intervalMilliseconds);expect(calls.restarts).toEqual(["mds_stores"]);
 await watch.tick(P.restartCooldownMilliseconds);expect(calls.restarts).toEqual(["mds_stores","mds_stores"]);
});

test("a failed read is reported once in both languages until it changes, and leaves the last runaway list in place",async()=>{
 const lines:string[]=[];let answer:Awaited<ReturnType<ReturnType<typeof systemDaemonPortV1>&{}["read"]>>={rows:[big]};
 const watch=createSystemDaemonWatchV1({read:async()=>answer,restart:async()=>false},line=>{lines.push(line);},()=>false);
 await watch.tick(0);expect(watch.latest()).toEqual([big]);
 answer={error:"/usr/bin/top exit 1: denied"};lines.length=0;
 await watch.tick(P.intervalMilliseconds);await watch.tick(2*P.intervalMilliseconds);
 expect(lines).toEqual(["[warden] cannot read the footprints of the system daemons: /usr/bin/top exit 1: denied","[warden] kann den Fussabdruck der Systemdienste nicht lesen: /usr/bin/top exit 1: denied"]);
 expect(watch.latest()).toEqual([big]);
});

test("the port never restarts a process outside the policy and exists only on the platforms of the policy",async()=>{
 expect(systemDaemonPortV1("linux")).toBeNull();expect(systemDaemonPortV1("win32")).toBeNull();
 const port=systemDaemonPortV1("darwin");expect(port).not.toBeNull();
 expect(await port!.restart("Finder")).toBe(false);
});

test.if(process.platform==="darwin")("on a Mac the live top reading of this process agrees with its native footprint",async()=>{
 const keep=new Uint8Array(600*1024*1024).fill(1),native=systemDarwinFootprintPortV1()!.footprint(process.pid)!;
 const read=await systemDaemonPortV1()!.read();
 expect("error" in read?read.error:"").toBe("");
 const own=("rows" in read?read.rows:[]).find(row=>row.pid===process.pid);
 expect(own,"this process holds 600 MB and is among the 40 largest").toBeDefined();
 expect(Math.abs(own!.megabytes-native/1048576)).toBeLessThan(Math.max(64,native/1048576*0.1));
 expect(keep[keep.length-1]).toBe(1);
},60_000);
