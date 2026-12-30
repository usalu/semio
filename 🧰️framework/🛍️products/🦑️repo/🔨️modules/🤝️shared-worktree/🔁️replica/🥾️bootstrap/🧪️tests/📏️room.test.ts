/** 🧪️ The room of a reachable pack is asked for before packing, the staged pack is not counted twice, and after a refusal nothing is packed again until the room is there. Scratch store and scratch repository only.
 * @see ../🟦️.ts `writeBootstrapArchiveV1` */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {randomBytes} from "node:crypto";
import {lstatSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import {seedV1,type ReplicaEventV1} from "../../🟦️.ts";
import {expectedPackBytesV1,packBytesOfCountV1,refreshBootstrapV1,writeBootstrapArchiveV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/📏️count-objects.json";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`room-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const git=(worktree:string,...args:readonly string[]):void=>{const ran=spawnSync("git",["-C",worktree,"-c","user.name=t","-c","user.email=t@t","-c","commit.gpgsign=false","-c","core.hooksPath=/dev/null",...args],{encoding:"utf8"});if(ran.status!==0)throw new Error(ran.stderr);};
async function server(){
 const store=temp("store"),worktree=temp("tree"),options={worktree,storeRoot:store,originId:"g1-server",groupId:"g1"};
 writeFileSync(join(worktree,"a.txt"),"hello\n");writeFileSync(join(worktree,"blob.bin"),randomBytes(3*1024*1024));
 git(worktree,"init","-q");git(worktree,"add","-A");git(worktree,"commit","-qm","seed");
 await seedV1(options);
 return{store,worktree,options};
}
const noted=(worktree:string,bytes:number):void=>{mkdirSync(join(worktree,".cache","f"),{recursive:true});writeFileSync(join(worktree,".cache","f","bootstrap-pack.json"),JSON.stringify({version:1,bytes,wallMs:1}));};
const packed=(events:readonly ReplicaEventV1[]):number=>events.filter(event=>event.stage==="bootstrap-pack"&&event.done===0).length;

test("the count-objects cases and the Python oracle",()=>{
 for(const row of fixture.cases)expect([row.name,packBytesOfCountV1(row.text)??null]).toEqual([row.name,row.bytes]);
 const ran=spawnSync("python3",["-I",join(import.meta.dir,"📏️room.py")],{encoding:"utf8"});
 expect([ran.status,ran.stdout.trim()]).toEqual([0,`${fixture.cases.length} cases, 0 failed`]);
});

test("without a note the estimate is what git counts, with one the last pack, and a build notes its own",async()=>{
 const{worktree,options}=await server();
 expect(await expectedPackBytesV1(worktree)).toBeGreaterThan(3*1024*1024);
 await writeBootstrapArchiveV1(options);
 const note=JSON.parse(readFileSync(join(worktree,".cache","f","bootstrap-pack.json"),"utf8")) as {bytes:number};
 const check=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/PackSize"});
 expect([check(note),check.errors??[],await expectedPackBytesV1(worktree)]).toEqual([true,[],note.bytes]);
 expect(note.bytes).toBeGreaterThan(3*1024*1024);
});

test("a volume without room for the last pack and its copy in the archive is refused before anything is packed",async()=>{
 const{worktree,options}=await server(),events:ReplicaEventV1[]=[];
 noted(worktree,1_000_000_000);
 await expect(writeBootstrapArchiveV1({...options,space:async()=>({free:1_500_000_000,total:10_000_000_000}),reserveBytes:1},undefined,event=>events.push(event))).rejects.toMatchObject({key:"space"});
 expect(packed(events)).toBe(0);
});

test("the staged pack that already lies on the disk is not asked for a second time",async()=>{
 const{worktree,options}=await server();
 const first=await writeBootstrapArchiveV1(options),tar=lstatSync(first.archive).size,pack=await expectedPackBytesV1(worktree);
 let looks=0;
 const second=await writeBootstrapArchiveV1({...options,force:true,space:async()=>({free:++looks===1?100*tar:tar+Math.floor(pack/2),total:1000*tar}),reserveBytes:1,graceMilliseconds:3_600_000});
 expect([looks,second.outcome]).toEqual([2,"built"]);
});

test("after a refusal the free space is looked at until there is room, and only then is packed",async()=>{
 const{worktree,options}=await server(),events:ReplicaEventV1[]=[],stop=new AbortController();
 noted(worktree,1_000_000_000);
 let looks=0,slept=0;
 await refreshBootstrapV1({...options,minutes:30,reserveBytes:1,space:async()=>({free:++looks<40?1_500_000_000:100_000_000_000,total:200_000_000_000}),sleep:async()=>{if(++slept>500||events.some(event=>event.event==="progress"&&event.stage==="bootstrap"&&event.done===event.total))stop.abort();}},stop.signal,event=>events.push(event));
 expect(events.filter(event=>event.event==="skipped"&&event.reason==="space").length).toBe(1);
 expect([packed(events),looks>=40]).toEqual([1,true]);
});
