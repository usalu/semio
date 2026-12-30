import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {acquireResourceLease,type ResourceLease} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {createMcpModelCopyStoreV1,mcpModelCopiesRootV1,type McpModelCopiesV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import rows from "./🔣️.json" with {type:"json"};
import places from "./root.json" with {type:"json"};

const files=["📦️component.wasm","🔣️.json"];
const generations:Record<string,string>={one:"1".repeat(24),two:"2".repeat(24),three:"3".repeat(24)};
const made:string[]=[];
afterAll(()=>{for(const path of made)rmSync(path,{recursive:true,force:true});});
const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>{},yieldContinuation:async()=>{}};

function scene(){
 const base=mkdtempSync(join(tmpdir(),"semio-copies-"));made.push(base);
 const root=join(base,"shared"),reports:string[]=[];
 const source=(model:string)=>{
  const path=join(base,"image","browser","prototype","component-models","f".repeat(24),generations[model]!);mkdirSync(path,{recursive:true});
  for(const file of files)writeFileSync(join(path,file),`${model}:${file}`);
  return{pluginId:"writer",root:path,files,recheck:async()=>{}};
 };
 const session=()=>{
  const space={free:2**50},claims:ResourceLease[]=[];
  const lease:typeof acquireResourceLease=async options=>{const held=await acquireResourceLease(options);if(options.mode==="shared")claims.push(held);return held;};
  const store=createMcpModelCopyStoreV1(root,{lease,space:()=>({free:space.free,capacity:2**40}),report:line=>reports.push(line)});
  const die=()=>{for(const claim of claims)claim.release();};
  return{space,store,claims,die,held:[] as McpModelCopiesV1[]};
 };
 const directory=()=>{const parent=join(root,"browser","prototype","component-models");return join(parent,readdirSync(parent)[0]!);};
 const copies=()=>{try{return readdirSync(directory()).filter(name=>/^[a-f0-9]{24}$/u.test(name)).map(name=>Object.keys(generations).find(model=>generations[model]===name)!).sort();}catch{return[];}};
 const bytes=(path:string)=>files.map(file=>readFileSync(join(path,file),"utf8"));
 return{root,reports,source,session,directory,copies,bytes};
}

for(const row of rows)test("shared model copies: "+row.name,async()=>{
 const{reports,source,session,directory,copies,bytes}=scene(),sessions=new Map<string,ReturnType<typeof session>>(),db=new Database(":memory:");
 db.run("create table holding(at integer primary key, session text, model text, state text)");
 let refusals=0;
 try{for(const step of row.steps as {do:string;session?:string;model?:string;free?:number;refused?:boolean;copies:string[]}[]){
  const actor=step.session?sessions.get(step.session)??session():undefined;
  if(actor)sessions.set(step.session!,actor);
  if(step.do==="take"){
   actor!.space.free=step.free??2**50;
   const wanted=source(step.model!),held=await actor!.store.take([wanted],control);
   expect(held===undefined).toBe(step.refused===true);
   if(held){actor!.held.push(held);expect(bytes(held.roots[0]!)).toEqual(bytes(wanted.root));db.run("insert into holding(session,model,state) values(?,?,'live')",[step.session!,step.model!]);}
   else expect(reports).toHaveLength(++refusals);
  }else if(step.do==="end"){
   await actor!.held.shift()!.release();
   const live=db.query<{total:number},[string]>("select count(*) total from holding where session=? and state='live'").get(step.session!)!.total;
   if(live>1){db.run("delete from holding where session=? and state='lingering'",[step.session!]);db.run("update holding set state='lingering' where at=(select min(at) from holding where session=? and state='live')",[step.session!]);}
   else db.run("delete from holding where session=?",[step.session!]);
  }else if(step.do==="die"){actor!.die();db.run("update holding set state='dead' where session=?",[step.session!]);}
  else writeFileSync(join(directory(),generations[step.model!]!,files[0]!),"changed");
  expect(copies()).toEqual(step.copies);
  if(step.do==="take"||step.do==="end")expect(db.query<{model:string},[]>("select distinct model from holding where state<>'dead' order by model").all().map(owner=>owner.model)).toEqual(step.copies);
 }}finally{db.close();}
});

test("the protocol and its two languages are closed",()=>{
 const ajv=new Ajv({strict:false});
 expect(ajv.validate({type:"array",items:{type:"object",required:["name","steps"],properties:{steps:{type:"array",items:{type:"object",required:["do","copies"],properties:{do:{enum:["take","end","die","change"]}}}}}}},rows)).toBe(true);
 for(const texts of[schema.definitions.Refused.const,schema.definitions.NoRoom.const])expect(Object.keys(texts)).toEqual(["en","de"]);
});

test("removal by the last owner never takes the copy another session is taking",async()=>{
 const{source,session,bytes}=scene(),wanted=source("one");
 for(let round=0;round<20;round++){
  const first=session(),second=session(),held=(await first.store.take([wanted],control))!;
  const[,taken]=await Promise.all(round%2?[held.release(),second.store.take([wanted],control)]:[new Promise<void>(resolve=>setTimeout(resolve,round%5)).then(held.release),second.store.take([wanted],control)]);
  expect(bytes((taken as McpModelCopiesV1).roots[0]!)).toEqual(bytes(wanted.root));
  await(taken as McpModelCopiesV1).release();
 }
},60_000);

test("a copy cut off in the middle is never served and the next session completes it",async()=>{
 const{root,source,session,directory,copies,bytes}=scene(),wanted=source("one");
 const child=(exitAt:number)=>Bun.spawn([process.execPath,join(import.meta.dirname,"👶️session.ts"),root,wanted.root,String(exitAt)],{stdout:"inherit",stderr:"inherit"}).exited;
 expect(await child(3)).toBe(3);
 expect(copies()).toEqual([]);
 expect(existsSync(join(directory(),schema.definitions.Protocol.const.partialPrefix+generations.one,files[0]!))).toBe(true);
 expect(await child(0)).toBe(0);
 expect(copies()).toEqual(["one"]);
 const next=session();next.space.free=0;
 const held=(await next.store.take([wanted],control))!;
 expect(bytes(held.roots[0]!)).toEqual(bytes(wanted.root));
 await held.release();
 expect(copies()).toEqual([]);
},60_000);

test("claims taken over by another owner keep the copy after the first lets go",async()=>{
 const{source,session,copies}=scene(),preparer=session(),held=(await preparer.store.take([source("one")],control))!;
 const front=await Promise.all(preparer.claims.map(claim=>acquireResourceLease({directory:join(dirname(dirname(dirname(dirname(dirname(held.roots[0]!))))),"leases"),resource:claim.resource,mode:"shared",signal:control.signal,timeoutMs:0})));
 expect(front).toHaveLength(1);
 await held.release();
 await session().store.sweep();
 expect(copies()).toEqual(["one"]);
 for(const claim of front)claim.release();
 await session().store.sweep();
 expect(copies()).toEqual([]);
});

test("a claim that cannot be read keeps its copy",async()=>{
 const{root,source,session,copies}=scene(),actor=session();
 await actor.store.take([source("one")],control);
 actor.die();
 const leases=join(root,schema.definitions.Protocol.const.leases),before=new Set<string>();
 for(const name of readdirSync(leases))before.add(name);
 for(const name of before)writeFileSync(join(leases,name),"not a database");
 await session().store.sweep();
 expect(copies()).toEqual(["one"]);
});

test("a cancelled copy leaves neither a claim nor a part",async()=>{
 const{source,session,copies,directory}=scene(),stopped=new AbortController(),actor=session();
 await expect(actor.store.take([source("one")],{...control,signal:stopped.signal,publish:async()=>{stopped.abort(Error("stop"));}})).rejects.toThrow("stop");
 expect(copies()).toEqual([]);
 expect(readdirSync(directory())).toEqual([]);
});

for(const row of places)test(`the shared folder lies in the user cache of ${row.platform} with ${JSON.stringify(row.environment)}`,()=>{
 expect(mcpModelCopiesRootV1(row.home,row.platform,row.environment as Record<string,string|undefined>)).toBe(row.root);
});
