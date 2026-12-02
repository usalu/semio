import {afterAll,expect,setDefaultTimeout,test} from "bun:test";
import {spawn,spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createIndexLockReclaimerV1,judgeIndexLockV1,readProcessTableV1,type ProcessEntryV1} from "../🟦️.ts";

type Case=Readonly<{name:string;platform:NodeJS.Platform;root?:string;ageMs:number;sight:{ino:number;size:number;mtimeMs:number};previous:{ino:number;size:number;mtimeMs:number}|null;table:ProcessEntryV1[]|null;expect:{remove:boolean;reason:string}}>;
const fixture=JSON.parse(readFileSync(join(import.meta.dirname,"🧫️fixtures","🔣️.json"),"utf8")) as {root:string;cases:Case[]};
setDefaultTimeout(60_000);
const directories:string[]=[];
afterAll(()=>{for(const directory of directories)rmSync(directory,{recursive:true,force:true});});

function repository():string{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"index-lock-")));
 directories.push(root);
 expect(spawnSync("git",["init","-q"],{cwd:root}).status).toBe(0);
 writeFileSync(join(root,"a.txt"),"a");
 return root;
}

function lockOf(root:string,ageSeconds:number,body=""):string{
 const lock=join(root,".git","index.lock"),then=new Date(Date.now()-ageSeconds*1000);
 writeFileSync(lock,body);
 utimesSync(lock,then,then);
 return lock;
}

for(const item of fixture.cases)test(`judge: ${item.name}`,()=>{
 const verdict=judgeIndexLockV1({ageMs:item.ageMs,sight:item.sight,previous:item.previous??undefined,table:item.table,root:item.root??fixture.root,platform:item.platform});
 expect(verdict).toEqual(item.expect as typeof verdict);
});

test("a stale empty lock with no git process is removed with one bilingual line, and git works again",async()=>{
 const root=repository(),lock=lockOf(root,300),lines:string[]=[];
 expect(spawnSync("git",["add","a.txt"],{cwd:root}).status).not.toBe(0);
 const result=await createIndexLockReclaimerV1({root,notice:line=>lines.push(line),table:async()=>[]}).sweep();
 expect(result.action).toBe("removed");
 expect(existsSync(lock)).toBe(false);
 expect(lines).toHaveLength(1);
 expect(lines[0]).toContain("Removed the stale .git/index.lock");
 expect(lines[0]).toContain("Das verwaiste .git/index.lock wurde entfernt");
 expect(spawnSync("git",["add","a.txt"],{cwd:root}).status).toBe(0);
});

test("a lock with a live git process of the repository is never touched, a process of another directory does not count",async()=>{
 const root=repository(),lock=lockOf(root,300),lines:string[]=[];
 const holder:ProcessEntryV1={pid:1,command:"git commit -S",cwd:join(root,"sub")};
 const other:ProcessEntryV1={pid:2,command:"git status",cwd:tmpdir()};
 const keep=createIndexLockReclaimerV1({root,notice:line=>lines.push(line),table:async()=>[holder,other]});
 expect((await keep.sweep()).reason).toBe("holder");
 expect((await keep.sweep()).reason).toBe("holder");
 expect(existsSync(lock)).toBe(true);
 expect(lines).toHaveLength(1);
 expect((await createIndexLockReclaimerV1({root,notice:()=>{},table:async()=>[other]}).sweep()).action).toBe("removed");
});

test("a young lock, an unreadable table and a growing lock stay; a non-empty lock goes only when seen unchanged twice",async()=>{
 const root=repository(),young=lockOf(root,5);
 const quiet=()=>{};
 expect((await createIndexLockReclaimerV1({root,notice:quiet,table:async()=>[]}).sweep()).reason).toBe("young");
 expect(existsSync(young)).toBe(true);
 const old=lockOf(root,300);
 expect((await createIndexLockReclaimerV1({root,notice:quiet,table:async()=>null}).sweep()).reason).toBe("table-unavailable");
 expect(existsSync(old)).toBe(true);
 lockOf(root,300,"half written index");
 const twice=createIndexLockReclaimerV1({root,notice:quiet,table:async()=>[]});
 expect((await twice.sweep()).reason).toBe("growing");
 expect(existsSync(old)).toBe(true);
 expect((await twice.sweep()).action).toBe("removed");
});

test("a lock that changes while the process table is read is kept and not reported",async()=>{
 const root=repository(),lock=lockOf(root,300),lines:string[]=[];
 const result=await createIndexLockReclaimerV1({root,notice:line=>lines.push(line),table:async()=>{writeFileSync(lock,"a git took over");return [];}}).sweep();
 expect(result).toMatchObject({action:"kept",reason:"changed"});
 expect(existsSync(lock)).toBe(true);
 expect(lines).toHaveLength(0);
});

test("the real process table sees a live git process in the repository and the lock stays; after it ends the lock goes",async()=>{
 if(process.platform==="win32")return;
 const root=repository(),lock=lockOf(root,300),lines:string[]=[];
 const child=spawn("git",["cat-file","--batch"],{cwd:root,stdio:["pipe","ignore","ignore"]});
 try{
  await Bun.sleep(400);
  const table=await readProcessTableV1();
  expect(table).not.toBeNull();
  expect(table!.some(entry=>entry.pid===child.pid&&entry.cwd!==null&&realpathSync(entry.cwd)===root)).toBe(true);
  const reclaimer=createIndexLockReclaimerV1({root,notice:line=>lines.push(line)});
  expect((await reclaimer.sweep()).reason).toBe("holder");
  expect(existsSync(lock)).toBe(true);
 }finally{child.stdin.end();child.kill();}
 await new Promise(done=>child.once("exit",done));
 expect((await createIndexLockReclaimerV1({root,notice:line=>lines.push(line)}).sweep()).action).toBe("removed");
 expect(existsSync(lock)).toBe(false);
});

test("a directory without .git is left alone",async()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"index-lock-none-")));
 directories.push(root);
 mkdirSync(join(root,"x"));
 expect(await createIndexLockReclaimerV1({root,notice:()=>{},table:async()=>[]}).sweep()).toEqual({action:"none"});
});
