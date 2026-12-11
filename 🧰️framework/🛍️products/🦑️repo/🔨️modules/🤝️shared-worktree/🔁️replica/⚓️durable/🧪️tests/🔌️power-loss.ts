import {afterAll,expect,mock,setDefaultTimeout,test} from "bun:test";
import {existsSync,lstatSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,statSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,resolve,sep} from "node:path";

setDefaultTimeout(900_000);

/** 🔌️ The error that stands for the power going off right after one filesystem mutation. */
class PowerLoss extends Error{}

type Pending={path:string;previous:Buffer|null;mtime:number};

/** 🔌️ Replaces `node:fs/promises` with a copy that keeps the page cache of a machine: a file written and not fsynced is dirty, a rename or unlink stays pending until its directory is fsynced (POSIX) or the durability sentinel is fsynced (NTFS log). `cut` turns the worktree into what a power loss right now leaves on disk, as NTFS left it on 2026-12-08: a dirty file keeps its size and time and holds NUL bytes, a pending rename or unlink is undone. `lie` makes the disk ignore the fsyncs of staged files (`data`) or of the barrier (`barrier`), as if the replica skipped them, so a test can show that each one is needed. */
async function installPowerLoss(){
 const real={...await import("node:fs/promises")} as unknown as Record<string,(...args:unknown[])=>Promise<unknown>>;
 const dirty=new Set<string>(),pending:Pending[]=[];
 let counter=0,armed=-1,dead=false,sentinel="",staged="",lies={data:false,barrier:false};
 const norm=(path:unknown):string=>resolve(String(path));
 const point=async<T>(run:()=>Promise<T>,release?:(value:T)=>Promise<unknown>):Promise<T>=>{
  if(dead)throw new PowerLoss("dead");
  const index=counter++,value=await run();
  if(index===armed){dead=true;await release?.(value);throw new PowerLoss(`power loss after mutation ${index}`);}
  return value;
 };
 const remember=(path:string):void=>{
  const exists=existsSync(path)&&lstatSync(path).isFile();
  pending.push({path,previous:exists?readFileSync(path):null,mtime:exists?statSync(path).mtimeMs:0});
 };
 const commit=(directory?:string):void=>{for(let index=pending.length-1;index>=0;index--)if(directory===undefined||dirname(pending[index]!.path)===directory)pending.splice(index,1);};
 const wrapped:Record<string,unknown>={...real};
 for(const name of ["writeFile","appendFile","truncate"])wrapped[name]=(...args:unknown[])=>point(async()=>{const value=await real[name]!(...args);dirty.add(norm(args[0]));return value;});
 wrapped.copyFile=(...args:unknown[])=>point(async()=>{const value=await real.copyFile!(...args);dirty.add(norm(args[1]));return value;});
 wrapped.rename=(...args:unknown[])=>point(async()=>{
  const from=norm(args[0]),to=norm(args[1]);
  remember(to);
  const value=await real.rename!(...args);
  if(dirty.delete(from))dirty.add(to);
  return value;
 });
 for(const name of ["unlink","rm"])wrapped[name]=(...args:unknown[])=>point(async()=>{remember(norm(args[0]));return real[name]!(...args);});
 wrapped.open=async(...args:unknown[])=>{
  const path=norm(args[0]),flags=String(args[1]??"r"),writes=/[wa+x]/u.test(flags);
  const handle=writes?await point(()=>real.open!(...args) as Promise<object>,value=>(value as {close():Promise<void>}).close()):await real.open!(...args) as object;
  const directory=!writes&&statSync(path).isDirectory();
  return new Proxy(handle,{get(target,property){
   const value=Reflect.get(target,property,target) as unknown;
   if(typeof value!=="function")return value;
   const call=(value as (...call:unknown[])=>Promise<unknown>).bind(target);
   if(property==="write"||property==="writeFile"||property==="appendFile"||property==="truncate")return (...rest:unknown[])=>point(async()=>{const result=await call(...rest);dirty.add(path);return result;});
   if(property==="sync"||property==="datasync")return (...rest:unknown[])=>point(async()=>{const result=await call(...rest);if(!(lies.data&&path.startsWith(staged)))dirty.delete(path);if(!lies.barrier){if(directory)commit(path);else if(path===sentinel)commit();}return result;});
   return call;
  }});
 };
 mock.module("node:fs/promises",()=>({...wrapped,default:wrapped}));
 return {
  reset:(worktree:string,lie:Readonly<{data?:boolean;barrier?:boolean}>={})=>{counter=0;armed=-1;dead=false;dirty.clear();pending.length=0;sentinel=resolve(worktree,".cache","f","durable");staged=resolve(worktree,".cache","f","tmp")+sep;lies={data:lie.data===true,barrier:lie.barrier===true};},
  arm:(index:number)=>{armed=index;},
  count:()=>counter,
  cut:(worktree:string):number=>{
   const root=resolve(worktree)+sep,inside=(path:string):boolean=>path.startsWith(root)&&!path.startsWith(join(root,".cache","f")+sep)||path.startsWith(join(root,".cache","f","tmp")+sep);
   const undone=new Set<string>();
   let torn=0;
   for(const item of [...pending].reverse()){
    if(!inside(item.path))continue;
    undone.add(item.path);
    if(item.previous===null)rmSync(item.path,{force:true});
    else{mkdirSync(dirname(item.path),{recursive:true});writeFileSync(item.path,item.previous);utimesSync(item.path,item.mtime/1000,item.mtime/1000);}
   }
   for(const path of dirty){
    if(!inside(path)||undone.has(path)||!existsSync(path))continue;
    const info=statSync(path);
    if(!info.isFile()||info.size===0)continue;
    writeFileSync(path,Buffer.alloc(info.size));utimesSync(path,info.atimeMs/1000,info.mtimeMs/1000);torn++;
   }
   dirty.clear();pending.length=0;dead=false;armed=-1;
   return torn;
  }
 };
}

const power=await installPowerLoss();
const {closeReplicaV1,followOnceV1,joinV1,openReplicaV1,publishOnceV1,seedV1,verifyV1}=await import("../../🟦️.ts");
type ReplicaOptionsV1=import("../../🟦️.ts").ReplicaOptionsV1;
type ReplicaV1=import("../../🟦️.ts").ReplicaV1;
type ReplicaEventV1=import("../../🟦️.ts").ReplicaEventV1;

const scratch:string[]=[],fast={pollMilliseconds:10,scanSeconds:1,debounceMilliseconds:5,persistMilliseconds:0,restartJitterMilliseconds:0,minimumUptimeMilliseconds:0,logFiles:[] as string[]};
const temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`power-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
let tick=1_700_000_000;
type Who={name:string;options:ReplicaOptionsV1;replica?:ReplicaV1;events:ReplicaEventV1[]};
const at=(who:Who,path:string):string=>join(who.options.worktree,...path.split("/"));
function write(who:Who,path:string,text:string):void{const file=at(who,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);utimesSync(file,tick,tick);tick++;}
const walk=(directory:string):string[]=>existsSync(directory)?readdirSync(directory,{withFileTypes:true}).flatMap(item=>item.isDirectory()?walk(join(directory,item.name)):[join(directory,item.name)]):[];
function shared(who:Who):Record<string,string>{
 const root=who.options.worktree,rows:Record<string,string>={};
 for(const file of walk(root)){const path=file.slice(root.length+1).split(sep).join("/");if(path.startsWith(".cache/")||path.startsWith(".git/"))continue;rows[path]=readFileSync(file,"utf8");}
 return rows;
}
const open=async(who:Who):Promise<void>=>{who.replica=await openReplicaV1(who.options,event=>who.events.push(event));};
function die(who:Who):void{who.replica=undefined;writeFileSync(join(who.options.worktree,".cache","f","daemon.lock"),JSON.stringify({version:1,pid:2147483646,startMs:1,originId:who.name}));}
async function settle(all:readonly Who[]):Promise<void>{for(let round=0;round<4;round++){for(const who of all)await publishOnceV1(who.replica!);for(const who of all)await followOnceV1(who.replica!);}}
const body=(name:string,version:number):string=>Array.from({length:40},(_,line)=>`export const ${name}${line}=${version};\n`).join("");

async function world():Promise<{a:Who;b:Who}>{
 const store=temp("store"),make=(name:string):Who=>({name,events:[],options:{worktree:temp(name),storeRoot:store,originId:name,groupId:"g1",...fast}}),a=make("a"),b=make("b");
 write(a,".gitignore","ignored\n");write(a,"src/one.ts",body("one",1));write(a,"src/two.ts",body("two",1));write(a,"gone.ts",body("gone",1));
 await seedV1(a.options);await joinV1(b.options);
 await open(a);await open(b);await settle([a,b]);
 write(a,"src/one.ts",body("one",2));write(a,"src/two.ts",body("two",2));write(a,"lib/new.ts",body("added",1));rmSync(at(a,"gone.ts"));
 await publishOnceV1(a.replica!);
 return {a,b};
}
const expected={".gitignore":"ignored\n","src/one.ts":body("one",2),"src/two.ts":body("two",2),"lib/new.ts":body("added",1)};

/** 🔁️ Cuts the power after every filesystem mutation of an apply round of `b` (follow, then close), restarts `b` and settles both machines; returns the crash points after which a tree differs from the expected one, holds NUL bytes or does not verify clean. */
async function sweep(lie:Readonly<{data?:boolean;barrier?:boolean}>={}):Promise<string[]>{
 const dry=await world();
 power.reset(dry.b.options.worktree,lie);await followOnceV1(dry.b.replica!);await closeReplicaV1(dry.b.replica!);await closeReplicaV1(dry.a.replica!);
 const total=power.count(),failed:string[]=[];
 expect(total).toBeGreaterThan(10);
 for(let index=0;index<total;index++){
  const w=await world();
  power.reset(w.b.options.worktree,lie);power.arm(index);
  try{await followOnceV1(w.b.replica!);await closeReplicaV1(w.b.replica!);}catch(error){if(!(error instanceof PowerLoss))throw error;}
  const torn=power.cut(w.b.options.worktree);
  die(w.b);await open(w.b);await settle([w.a,w.b]);
  const clean=Bun.deepEquals(shared(w.b),expected)&&Bun.deepEquals(shared(w.a),expected)&&(await verifyV1(w.a.options)).ok&&(await verifyV1(w.b.options)).ok;
  if(!clean)failed.push(`power loss after mutation ${index} of ${total} (${torn} torn)`);
  await closeReplicaV1(w.a.replica!);await closeReplicaV1(w.b.replica!);
 }
 return failed;
}

test("a power loss after any filesystem mutation of an apply round never leaves NUL files, publishes nothing torn and converges",async()=>{
 expect(await sweep()).toEqual([]);
});

test("the simulation catches an apply that skips the fsync of its bytes before the rename",async()=>{
 expect((await sweep({data:true})).length).toBeGreaterThan(0);
});

test("the simulation catches an apply whose rename is not made durable before the state row that names it",async()=>{
 expect((await sweep({barrier:true})).length).toBeGreaterThan(0);
});

test("a recorded file that turned into NUL bytes of its size is restored from the store, reported in both languages and never published",async()=>{
 const {a,b}=await world();
 await settle([a,b]);
 const file=at(b,"src/one.ts"),size=statSync(file).size;
 writeFileSync(file,Buffer.alloc(size));
 expect((await verifyV1(b.options)).drift.map(item=>[item.path,item.kind])).toEqual([["src/one.ts","torn"]]);
 await settle([a,b]);
 expect(shared(b)).toEqual(expected);
 expect(shared(a)).toEqual(expected);
 expect(b.events.filter(event=>event.event==="torn-restored").map(event=>event.path)).toEqual(["src/one.ts"]);
 const {tornFindingsV1}=await import("../../🛬️materialise/🟦️.ts");
 const [finding]=tornFindingsV1(b.replica!);
 expect(finding?.kind).toBe("torn-restored");
 expect(finding?.sample).toEqual(["src/one.ts"]);
 expect(finding?.en).toContain("src/one.ts");
 expect(finding?.de).toContain("src/one.ts");
 for(const who of [a,b])expect((await verifyV1(who.options)).drift).toEqual([]);
 await closeReplicaV1(a.replica!);await closeReplicaV1(b.replica!);
});
