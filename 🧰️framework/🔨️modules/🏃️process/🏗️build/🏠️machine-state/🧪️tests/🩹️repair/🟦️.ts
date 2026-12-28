/** 🩹️ Contract: a repair moves only content nobody holds, under an exclusive lock, and names why it refuses in both languages.
 * @see ../../🩹️repair/🟦️.ts
 * @see ./🔣️.json */
import {expect,test} from "bun:test";
import {spawn,spawnSync,type ChildProcess} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {directoryOpenersV1,decideDirectoryMoveV1,DirectoryHeldErrorV1,moveStrayContentV1} from "../../🩹️repair/🟦️.ts";
import cases from "./🔣️.json";

const world=()=>{const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"semio-repair-")),source=join(root,"b","r","m");mkdirSync(source,{recursive:true});return {root,source,quarantine:join(root,"b","r-stranded-1"),drop:()=>rmSync(root,{recursive:true,force:true})};};
const refusal=(work:()=>unknown):DirectoryHeldErrorV1=>{try{work();}catch(error){expect(error).toBeInstanceOf(DirectoryHeldErrorV1);return error as DirectoryHeldErrorV1;}throw Error("the repair did not refuse");};
const holder=async(script:string,argument:string,cwd?:string):Promise<ChildProcess>=>{const child=spawn(process.execPath,["-e",script+';console.log("held");setInterval(()=>{},1000)',argument],{stdio:["ignore","pipe","inherit"],...cwd===undefined?{}:{cwd}});await new Promise((done,fail)=>{child.once("error",fail);child.stdout!.once("data",done);});return child;};
const stop=async(child:ChildProcess)=>{const gone=new Promise(done=>child.once("exit",done));child.kill("SIGKILL");await gone;};

test("every shared decision case",()=>{for(const row of cases.decisions)expect(decideDirectoryMoveV1(row.facts,pid=>row.alive.includes(pid)),row.id).toEqual(row.expect as never);});

test("an empty directory is left as it is",()=>{const at=world();try{expect(moveStrayContentV1(at.source,at.quarantine)).toBeUndefined();expect(existsSync(at.quarantine)).toBe(false);}finally{at.drop();}});

test("foreign leftovers move whole into the quarantine",()=>{const at=world();try{mkdirSync(join(at.source,"cargo"));writeFileSync(join(at.source,"cargo","left"),"over");expect(moveStrayContentV1(at.source,at.quarantine)).toBe(at.quarantine);expect(readdirSync(at.source)).toEqual([]);expect(existsSync(join(at.quarantine,"cargo","left"))).toBe(true);}finally{at.drop();}},120_000);

test("a live lease keeps the directory, and the same lease of the dead process does not",async()=>{
 const at=world(),database=join(at.source,"held.sqlite");let child:ChildProcess|undefined;
 try{
  child=await holder('const {Database}=require("bun:sqlite");const held=new Database(process.argv[1]);held.exec("BEGIN EXCLUSIVE");globalThis.held=held',database);
  mkdirSync(join(at.source,"x.queue"));writeFileSync(join(at.source,"x.queue","00000001-"+child.pid!.toString(36)+"-owner"),"");
  const refused=refusal(()=>moveStrayContentV1(at.source,at.quarantine));
  expect(["open-file","live-lease"]).toContain(refused.reason);expect(refused.pid).toBe(child.pid!);expect(refused.en).toContain("nothing was moved");expect(refused.de).toContain("nichts wurde verschoben");
  expect(existsSync(database)).toBe(true);expect(existsSync(at.quarantine)).toBe(false);
  await stop(child);child=undefined;
  expect(moveStrayContentV1(at.source,at.quarantine)).toBe(at.quarantine);
 }finally{if(child)await stop(child);at.drop();}
},180_000);

test("a process that only works in the directory keeps it",async()=>{
 const at=world(),inside=join(at.source,"work");mkdirSync(inside);const child=await holder("0","",inside);
 try{if(process.platform!=="win32")expect(refusal(()=>moveStrayContentV1(at.source,at.quarantine)).reason).toBe("open-file");}finally{await stop(child);at.drop();}
},120_000);

test("of two processes at once only the one with the lock repairs",async()=>{
 const at=world();writeFileSync(join(at.source,"left"),"over");
 const child=await holder('const {Database}=require("bun:sqlite");const held=new Database(process.argv[1],{create:true});held.exec("BEGIN EXCLUSIVE");globalThis.held=held',join(at.root,"b",".r.repair.sqlite"));
 try{expect(refusal(()=>moveStrayContentV1(at.source,at.quarantine)).reason).toBe("repair-running");expect(existsSync(join(at.source,"left"))).toBe(true);}
 finally{await stop(child);}
 try{expect(moveStrayContentV1(at.source,at.quarantine)).toBe(at.quarantine);}finally{at.drop();}
},120_000);

test("the Python implementation agrees on every shared case",()=>{const run=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);expect(run.stdout.trim()).toBe("ok "+cases.decisions.length);});

test("on Linux an unreadable process of this user leaves the openers unknown, one of another user is left out",()=>{
 const gone=()=>{throw Object.assign(new Error("denied"),{code:"EACCES"});};
 const table=(owner:number)=>({uid:1,names:()=>["7","8"],owner:(pid:string)=>pid==="8"?owner:1,cwd:(pid:string)=>pid==="8"?gone():"/held/in",descriptors:()=>[],maps:()=>""});
 expect(directoryOpenersV1("/held","linux",table(1))).toBeNull();
 expect(directoryOpenersV1("/held","linux",table(2))).toEqual([7]);
});
