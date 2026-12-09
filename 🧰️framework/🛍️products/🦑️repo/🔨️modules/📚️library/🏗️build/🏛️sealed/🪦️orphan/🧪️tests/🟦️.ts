import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
import fixture from "./🔣️.json";
import {orphanPolicyV1,parentGoneV1,watchOrphanV1} from "../🟦️.ts";

const bases:string[]=[],scratch=():string=>{const base=realpathSync(mkdtempSync(join(tmpdir(),"semio-orphan-")));bases.push(base);return base;};
afterAll(()=>{for(const base of bases)rmSync(base,{recursive:true,force:true});});
const alive=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch{return false;}};
const until=async(done:()=>boolean,milliseconds:number):Promise<boolean>=>{for(const end=Date.now()+milliseconds;Date.now()<end;){if(done())return true;await Bun.sleep(50);}return done();};

test("a parent is gone when the process has another parent or the parent no longer exists, for every declared case",()=>{
 for(const row of fixture.cases)expect(parentGoneV1(row.parent,row.current,()=>row.alive),row.name).toBe(row.expected);
 expect(parentGoneV1(process.ppid)).toBe(false);
});

test("the watch stops a process once, says so in both languages, and never fires while the parent lives",async()=>{
 const lines:string[]=[];let stops=0,gone=false;
 const end=watchOrphanV1({pollMilliseconds:10,gone:()=>gone,stop:()=>{stops++;},write:text=>lines.push(text)});
 await Bun.sleep(60);expect(stops).toBe(0);
 gone=true;await Bun.sleep(80);end();
 expect(stops).toBe(1);
 expect(lines).toEqual([orphanPolicyV1.texts.en+"\n"+orphanPolicyV1.texts.de+"\n"]);
});

test("a door whose trampoline was killed stops by itself instead of running on beside a single-flight run",async()=>{
 const base=scratch(),pids=join(base,"pids.txt"),child=join(base,"child.mjs"),parent=join(base,"parent.mjs"),watch=pathToFileURL(join(import.meta.dir,"..","🟦️.ts")).href;
 writeFileSync(child,`import{watchOrphanV1}from${JSON.stringify(watch)};watchOrphanV1({pollMilliseconds:50,graceMilliseconds:2000});setInterval(()=>{},1000);`);
 writeFileSync(parent,`import{spawn}from"node:child_process";import{writeFileSync}from"node:fs";const c=spawn(process.execPath,[${JSON.stringify(child)}],{stdio:"ignore"});writeFileSync(${JSON.stringify(pids)},process.pid+" "+c.pid);setInterval(()=>{},1000);`);
 const trampoline=Bun.spawn([process.execPath,parent],{stdio:["ignore","ignore","ignore"]});
 expect(await until(()=>{try{return readFileSync(pids,"utf8").includes(" ");}catch{return false;}},10000)).toBe(true);
 const door=Number(readFileSync(pids,"utf8").split(" ")[1]);
 await Bun.sleep(300);expect(alive(door),"the door runs while its trampoline lives").toBe(true);
 trampoline.kill("SIGKILL");await trampoline.exited;
 const stopped=await until(()=>!alive(door),15000);
 if(!stopped)try{process.kill(door,"SIGKILL");}catch{}
 expect(stopped,"the orphaned door ended").toBe(true);
});
