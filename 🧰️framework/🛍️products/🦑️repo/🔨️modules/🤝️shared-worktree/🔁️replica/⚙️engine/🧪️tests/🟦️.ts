/** 🌐️ Plays the language-agnostic scenarios of the replica engine (`🧫️fixtures/🌐️scenarios.json`) against the TypeScript daemon; the Rust engine plays the same file, so both must reach the same shared trees, counts and lost copies.
 * @see ../🧬️schema/🔣️.json
 * @see ./🦀️.rs */
import {afterAll,expect,setDefaultTimeout,test} from "bun:test";
import Ajv from "ajv";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,statSync,utimesSync,writeFileSync,lstatSync,readlinkSync,symlinkSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🧫️fixtures/🌐️scenarios.json" with {type:"json"};
import traces from "./🧫️fixtures/🌪️traces.json" with {type:"json"};
import lineage from "./🧫️fixtures/🧬️lineage.json" with {type:"json"};
import {REBASELINE_POLICY_V1} from "../../../🎣️tiers/🟦️.ts";
import {closeReplicaV1,followOnceV1,joinV1,openReplicaV1,publishOnceV1,seedV1,refreshV1,type ReplicaOptionsV1,type ReplicaV1} from "../../🟦️.ts";

setDefaultTimeout(120_000);
const scratch:string[]=[];
const temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`engine-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const fast={pollMilliseconds:10,scanSeconds:1,debounceMilliseconds:5,persistMilliseconds:0,restartJitterMilliseconds:0,minimumUptimeMilliseconds:0,logFiles:[] as string[]};
type Who={options:ReplicaOptionsV1;replica?:ReplicaV1;dirty:string[]};
const tree=(root:string):Record<string,string>=>{
 const rows:Record<string,string>={};
 const walk=(directory:string):void=>{for(const item of readdirSync(directory,{withFileTypes:true})){
  const file=join(directory,item.name),path=file.slice(root.length+1);
  if(path===".cache"||path===".git")continue;
  if(lstatSync(file).isSymbolicLink())rows[path]=`->${readlinkSync(file)}`;else if(item.isDirectory())walk(file);else rows[path]=readFileSync(file,"utf8");
 }};
 walk(root);return rows;
};
const lostOf=(root:string):string[]=>{
 const base=join(root,".cache","f","lost"),out:string[]=[];
 if(!existsSync(base))return out;
 const walk=(directory:string,top:string):void=>{for(const item of readdirSync(directory,{withFileTypes:true}))item.isDirectory()?walk(join(directory,item.name),top):out.push(join(directory,item.name).slice(top.length+1));};
 for(const hlc of readdirSync(base))walk(join(base,hlc),join(base,hlc));
 return out.sort();
};

test("the scenario file follows its schema",()=>{
 const check=new Ajv({strict:false,allowUnionTypes:true}).compile({$ref:"#/definitions/Fixture",definitions:schema.definitions});
 for(const document of [fixture,traces,lineage])expect(check(document),JSON.stringify(check.errors?.[0])).toBe(true);
});

for(const scenario of [...fixture.scenarios,...traces.scenarios,...lineage.scenarios])test(scenario.name,async()=>{
 const store=temp("store"),people=new Map<string,Who>();
 const get=(name:string):Who=>{
  let who=people.get(name);
  if(who===undefined){who={options:{worktree:temp(name),storeRoot:store,originId:name,groupId:"g1",now:()=>Date.now()+(name.charCodeAt(0)-97)*1000,...fast},dirty:[]};people.set(name,who);}
  return who;
 };
 const ready=async(name:string):Promise<Who>=>{
  const who=get(name);
  if(who.replica===undefined){
   if(people.size===1&&!existsSync(join(who.options.worktree,".cache","f","machine.json")))await seedV1(who.options);
   else if(!(scenario as {unjoined?:boolean}).unjoined&&!existsSync(join(who.options.worktree,".cache","f","machine.json")))await joinV1(who.options);
   who.replica=await openReplicaV1(who.options);
  }
  return who;
 };
 try{
  for(const step of scenario.steps as Record<string,any>[]){
   const name=(step.who??"a") as string;
   if(step.do==="die"){
    const who=get(name);who.replica=undefined;
    writeFileSync(join(who.options.worktree,".cache","f","daemon.lock"),JSON.stringify({version:1,pid:2147483646,startMs:1,originId:name}));
    continue;
   }
   if(step.do==="race"){const pair=await Promise.all([name,step.peer as string].map(ready));await Promise.all(pair.map(each=>publishOnceV1(each.replica!,undefined,each.dirty.splice(0))));continue;}
   const who=await ready(name),target=join(who.options.worktree,...String(step.path??"x").split("/"));
   if(step.do==="write"){mkdirSync(dirname(target),{recursive:true});writeFileSync(target,step.text);chmodSync(target,step.executable===true?0o755:0o644);utimesSync(target,step.mtime,step.mtime);who.dirty.push(step.path);}
   else if(step.do==="link"){mkdirSync(dirname(target),{recursive:true});symlinkSync(step.text,target);who.dirty.push(step.path);}
   else if(step.do==="readonly")chmodSync(target,0o444);
   else if(step.do==="delete"){rmSync(target);for(let up=dirname(target);up!==who.options.worktree&&readdirSync(up).length===0;up=dirname(up))rmSync(up,{recursive:true});who.dirty.push(step.path);}
   else if(step.do==="publish"){
    const paths=who.dirty.splice(0),result=await publishOnceV1(who.replica!,undefined,paths);
    who.dirty.push(...result.retry);
    for(const [key,value] of Object.entries(step.expect??{}))expect((result as Record<string,unknown>)[key],`${scenario.name}: ${key}`).toBe(value);
   }
   else if(step.do==="refresh")await refreshV1(who.replica!);
   else if(step.do==="rebaseline"){const marker=join(who.options.worktree,REBASELINE_POLICY_V1.file);mkdirSync(dirname(marker),{recursive:true});writeFileSync(marker,JSON.stringify({version:1,sequence:1,by:"join",atMs:Date.now()}));}
   else if(step.do==="follow"){for(let round=0;round<3;round++)await followOnceV1(who.replica!,undefined,false,false);}
   else if(step.do==="expect"){
    if(step.tree!==undefined)expect(tree(who.options.worktree),`${scenario.name}: tree of ${name}`).toEqual(step.tree);
    for(const absent of step.absent??[])expect(existsSync(join(who.options.worktree,absent)),absent).toBe(false);
    for(const [file,bit] of Object.entries(step.executable??{}))expect((statSync(join(who.options.worktree,file)).mode&0o111)!==0,`${scenario.name}: executable bit of ${file} on ${name}`).toBe(bit as boolean);
    if(step.lost!==undefined)expect(lostOf(who.options.worktree),`${scenario.name}: lost of ${name}`).toEqual(step.lost);
   }
  }
 }finally{for(const who of people.values())if(who.replica!==undefined)await closeReplicaV1(who.replica);}
});

test("the independent Python reference model agrees with every scenario",()=>{
 const run=Bun.spawnSync([Bun.which("python3")??"python3","-I",join(import.meta.dir,"🐍️.py")],{stdout:"pipe",stderr:"pipe"});
 expect(run.exitCode,run.stdout.toString()+run.stderr.toString()).toBe(0);
});
