/** 📮️ Plays the multi-round stage scenarios of the replica engine (`🧫️fixtures/📮️stage.json`) against the TypeScript daemon with the real git as oracle: after every round the member's index must answer exactly like the archivist's; the Rust daemon plays the same file.
 * @see ../🧬️schema/🔣️.json
 * @see ../../🏃️daemon/🧪️tests/📮️.rs */
import {afterAll,expect,setDefaultTimeout,test} from "bun:test";
import Ajv from "ajv";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🧫️fixtures/📮️stage.json" with {type:"json"};
import {closeReplicaV1,followOnceV1,joinV1,openReplicaV1,publishOnceV1,seedV1,type ReplicaOptionsV1,type ReplicaV1} from "../../🟦️.ts";

setDefaultTimeout(180_000);
const scratch:string[]=[];
const temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`stage-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const fast={pollMilliseconds:10,scanSeconds:1,debounceMilliseconds:5,persistMilliseconds:0,restartJitterMilliseconds:0,minimumUptimeMilliseconds:0,logFiles:[] as string[]};
const environment={...process.env,GIT_AUTHOR_NAME:"t",GIT_AUTHOR_EMAIL:"t@example.test",GIT_COMMITTER_NAME:"t",GIT_COMMITTER_EMAIL:"t@example.test",GIT_CONFIG_GLOBAL:"/dev/null",GIT_CONFIG_NOSYSTEM:"1"};
const cli=(root:string,args:readonly string[]):string=>{
 const run=Bun.spawnSync(["git",...args],{cwd:root,env:environment,stdout:"pipe",stderr:"pipe"});
 if(run.exitCode!==0)throw Error(`git ${args.join(" ")}: ${run.stderr.toString()}`);
 return run.stdout.toString();
};
type Who={options:ReplicaOptionsV1;replica?:ReplicaV1};
const gitAvailable=Bun.spawnSync(["git","--version"]).exitCode===0&&process.platform!=="win32";

test("the stage scenario file follows its schema",()=>{
 const check=new Ajv({strict:false,allowUnionTypes:true}).compile({$ref:"#/definitions/StageFixture",definitions:schema.definitions});
 expect(check(fixture),JSON.stringify(check.errors?.[0])).toBe(true);
});

for(const scenario of fixture.scenarios)(gitAvailable?test:test.skip)(scenario.name,async()=>{
 const store=temp("store"),people=new Map<string,Who>();
 const ready=async(name:string):Promise<Who>=>{
  let who=people.get(name);
  if(who===undefined){who={options:{worktree:temp(name),storeRoot:store,originId:name,groupId:"g1",...fast}};people.set(name,who);}
  if(who.replica===undefined){
   if(name==="g1-server")await seedV1(who.options);else await joinV1(who.options);
   who.replica=await openReplicaV1(who.options);
  }
  return who;
 };
 try{
  await ready("g1-server");await ready("g1-m01");
  for(const step of scenario.steps as Record<string,any>[]){
   const name=(step.who??"g1-server") as string;
   if(step.do==="settle"){
    for(let round=0;round<step.rounds;round++){
     for(const who of people.values())await publishOnceV1(who.replica!);
     for(const who of people.values())for(let pass=0;pass<2;pass++)await followOnceV1(who.replica!);
    }
    continue;
   }
   const who=await ready(name),root=who.options.worktree;
   if(step.do==="git")cli(root,step.args);
   else if(step.do==="write"){const target=join(root,...String(step.path).split("/"));mkdirSync(dirname(target),{recursive:true});writeFileSync(target,step.text);}
   else if(step.do==="expect"){
    if(step.same!==undefined)for(const command of step.commands)expect(cli(root,command),`${scenario.name}: git ${command.join(" ")} on ${name}`).toBe(cli(people.get(step.same)!.options.worktree,command));
    if(step.answer!==undefined)expect(cli(root,step.commands[0]).split("\n").filter(line=>line!==""),`${scenario.name}: ${step.commands[0].join(" ")} on ${name}`).toEqual(step.answer);
   }
  }
 }finally{for(const who of people.values())if(who.replica!==undefined)await closeReplicaV1(who.replica);}
});
