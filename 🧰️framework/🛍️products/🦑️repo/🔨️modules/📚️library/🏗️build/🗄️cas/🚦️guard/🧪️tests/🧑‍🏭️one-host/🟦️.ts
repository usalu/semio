/** 🧑‍🏭️ Contract: while a living process plays the cache host of a store, no other process cleans it up, whatever rules that one carries; without a living host everybody cleans up as before. */
import {afterAll,expect,test} from "bun:test";
import {spawn,spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {processIdentityForPidV1} from "../../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {casRoleDirectoryV1,casRoleHolderV1,declareCasRoleV1} from "../../../🌡️partition/🟦️.ts";
import {CAS_POLICY_V1} from "../../../🧬️schema/🟦️.ts";
import {createCasStoreV1} from "../../../🗃️store/🟦️.ts";
import {casForeignHostV1,createCasGuardV1,resetCasGuardsV1} from "../../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();mkdirSync(artifacts,{recursive:true});
const base=mkdtempSync(join(artifacts,"guard-one-host-")),other=spawn(process.execPath,["-e","setInterval(()=>{},1000)"],{stdio:"ignore"});
afterAll(()=>{other.kill("SIGKILL");rmSync(base,{recursive:true,force:true});});
const SIZE=4096,COUNT=6,HOUR=3_600_000;
let count=0;

function filled():Readonly<{root:string;left():number;second():Promise<string>}>{
 const root=join(base,"store"+count++),store=createCasStoreV1({root}),files=Array.from({length:COUNT},(_,at)=>{
  const bytes=Buffer.alloc(SIZE,at+1),file=store.objectPath(createHash("sha256").update(bytes).digest("hex"));
  mkdirSync(dirname(file),{recursive:true});writeFileSync(file,bytes);const old=new Date(Date.now()-48*HOUR);utimesSync(file,old,old);return file;
 });
 writeFileSync(join(root,"v1","usage.json"),JSON.stringify({version:1,bytes:SIZE*COUNT,atMs:Date.now()-1000}));
 return{root,left:()=>files.filter(existsSync).length,second:()=>new Promise((accept,reject)=>{
  const child=spawn(process.execPath,[join(import.meta.dir,"🧒️second.ts"),JSON.stringify({root,home:join(base,"home"),capBytes:SIZE*2,heldBytes:SIZE*COUNT})],{stdio:["ignore","pipe","pipe"]});let text="";
  child.stdout.on("data",data=>{text+=data;});child.stderr.on("data",data=>{text+=data;});child.on("error",reject);child.on("close",()=>accept(text));
 })};
}

function declared(root:string,host:string):void{
 const now=Date.now(),file=join(casRoleDirectoryV1(root),"cache-host.json"),write=(row:unknown):void=>{mkdirSync(dirname(file),{recursive:true});writeFileSync(file,JSON.stringify(row));},live={version:1,role:"cache-host",renewedAtMs:now,expiresAtMs:now+HOUR};
 if(host==="mine")declareCasRoleV1(root,"cache-host");
 if(host==="other")declareCasRoleV1(root,"cache-host",CAS_POLICY_V1,now,processIdentityForPidV1(other.pid!));
 if(host==="dead")write({...live,holder:{pid:2_000_000_000,startMs:1}});
 if(host==="unnamed")write(live);
 if(host==="expired")write({...live,expiresAtMs:now-1,holder:processIdentityForPidV1(other.pid!)});
}

test("the cases say who cleans up, as an independent model does",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify(vectors),encoding:"utf8"});expect(run.stderr).toBe("");expect(JSON.parse(run.stdout)).toEqual(vectors.cases.map(row=>row.cleans));
 for(const row of vectors.cases){const root=join(base,"case"+count++);mkdirSync(join(root,"v1"),{recursive:true});declared(root,row.host);expect([row.host,casForeignHostV1(root)===undefined]).toEqual([row.host,row.cleans]);}
});

test("a second process with rules of its own removes nothing from the store of a running cache host",async()=>{
 const store=filled();declareCasRoleV1(store.root,"cache-host");
 expect(await store.second()).toBe("done\n");
 expect(store.left(),"nothing is removed").toBe(COUNT);
},60_000);

test("the same second process cleans up when no cache host lives",async()=>{
 const store=filled();expect(await store.second()).toBe("done\n");expect(store.left(),"its rules evict").toBeLessThan(COUNT);
 const orphan=filled();declared(orphan.root,"dead");expect(await orphan.second()).toBe("done\n");expect(orphan.left(),"a dead host protects nothing").toBeLessThan(COUNT);
},60_000);

test("a cache that hands over never takes the role back from its younger successor",()=>{
 const root=join(base,"handover");mkdirSync(join(root,"v1"),{recursive:true});const old=processIdentityForPidV1(other.pid!),mine=processIdentityForPidV1(process.pid),[elder,younger]=old.startMs<mine.startMs?[old,mine]:[mine,old];
 declareCasRoleV1(root,"cache-host",CAS_POLICY_V1,Date.now(),elder);declareCasRoleV1(root,"cache-host",CAS_POLICY_V1,Date.now(),younger);declareCasRoleV1(root,"cache-host",CAS_POLICY_V1,Date.now(),elder);
 expect(casRoleHolderV1(root,"cache-host")).toEqual({pid:younger.pid,startMs:younger.startMs});
 expect(JSON.parse(readFileSync(join(casRoleDirectoryV1(root),"cache-host.json"),"utf8"))).toMatchObject({role:"cache-host",holder:{pid:younger.pid}});
});

test("a host that lives but hangs does not stall the writers: after the bound the waiting process cleans up itself, not before",async()=>{
 resetCasGuardsV1();const store=filled();declared(store.root,"other");
 const guard=createCasGuardV1({root:store.root,home:join(base,"home"),policy:{...CAS_POLICY_V1,capBytes:SIZE*2,minimumCapBytes:1,minAgeMs:1000,lockWaitMs:1500},partition:()=>({partition:"/v",totalBytes:10**12,freeBytes:1000}),usage:async()=>SIZE*COUNT});
 const write=guard.admit(1).catch(()=>undefined);await Bun.sleep(700);expect(store.left(),"the host has its time").toBe(COUNT);
 await write;await guard.settle();expect(store.left(),"then the writer helps itself").toBeLessThan(COUNT);
},60_000);

test("a write that waits for relief is admitted when the host brings it within the bound",async()=>{
 resetCasGuardsV1();const store=filled();declared(store.root,"other");
 let freeBytes=1000;setTimeout(()=>{freeBytes=5*10**11;},1500);
 const guard=createCasGuardV1({root:store.root,home:join(base,"home"),policy:{...CAS_POLICY_V1,lockWaitMs:20_000},partition:()=>({partition:"/v",totalBytes:10**12,freeBytes,role:"cache-host"}),usage:async()=>SIZE*COUNT});
 const started=Date.now();expect((await guard.admit(1)).action).not.toBe("refuse");await guard.settle();
 expect(Date.now()-started).toBeGreaterThanOrEqual(1400);expect(store.left()).toBe(COUNT);
},60_000);
