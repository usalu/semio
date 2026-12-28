/** 🧪️ The selection and both steps of `🧹️clear-old-units.ts` on a scratch cache and store: the Python oracle names the same entries, what stayed holds its objects, and `back` restores every file. */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";

const scratch=mkdtempSync(join(tmpdir(),"clear-units-")),root=join(scratch,"image/u"),also=join(scratch,"live/u"),cas=join(scratch,"cas");
afterAll(()=>rmSync(scratch,{recursive:true,force:true}));
const since="2026-12-24T16:20:00Z",old=new Date("2026-12-23T10:00:00Z"),fresh=new Date("2026-12-24T18:00:00Z");
const digest=(letter:string)=>letter.repeat(64),object=(hash:string)=>join(cas,"v1/o",hash.slice(0,2),hash.slice(2));
const put=(path:string,text:string,time?:Date)=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);if(time)utimesSync(path,time,time);};
const rows=[["old-unused","a",old,true],["old-looked-up","b",old,false],["written-since","c",fresh,false],["old-pinned","d",old,false],["old-shares-object","e",old,true]] as const;
for(const[name,letter,time] of rows){put(join(root,"e",letter+letter,digest(letter),"1.json"),JSON.stringify({crate:name,outputs:[{sha256:digest(letter)},...letter==="e"?[{sha256:digest("9")}]:[]]}),time);put(object(digest(letter)),name,old);}
put(object(digest("9")),"shared",old);
put(join(also,"e","ff",digest("f"),"1.json"),JSON.stringify({crate:"live-check",outputs:[{sha256:digest("9")}]}),old);
put(join(also,"x","lane.jsonl"),JSON.stringify({atMs:fresh.getTime(),kind:"hit",key:digest("b")})+"\n");
put(join(root,"i","lane.1.jsonl"),digest("d")+"\n",fresh);
const run=(...words:string[])=>spawnSync(process.execPath,[join(import.meta.dir,"🧹️clear-old-units.ts"),...words,`--root=${root}`,`--also=${also}`,`--cas=${cas}`,`--since=${since}`],{encoding:"utf8",env:{...process.env,CLEAR_UNITS_TEST:"1"}});
const file=(letter:string)=>join(root,"e",letter+letter,digest(letter),"1.json");

test("list, move, back, move and reclaim take exactly what the oracle names",()=>{
 const oracle=spawnSync(process.env.SEMIO_TEST_PYTHON_BINARY??"python3",["-I","-c","import json,sys\nprint(json.dumps([n for n,age,used in json.load(sys.stdin) if age=='old' and not used]))"],{input:JSON.stringify(rows.map(([name,letter,time])=>[name,time===old?"old":"fresh",letter==="b"||letter==="d"])),encoding:"utf8"});
 expect(JSON.parse(oracle.stdout)).toEqual(rows.filter(row=>row[3]).map(row=>row[0]));
 const list=run("list");expect(list.status,list.stderr).toBe(0);expect(list.stdout).toContain("entry files 2, unit keys 2, objects named by nothing else 2,");
 const moved=()=>{const result=run("move");expect(result.status,result.stderr).toBe(0);return result.stdout.trim().split(" to ")[1]!;};
 const first=moved();expect(rows.map(([,letter])=>existsSync(file(letter)))).toEqual([false,true,true,true,false]);
 expect(run("back",first).status).toBe(0);expect(rows.every(([,letter])=>existsSync(file(letter)))).toBe(true);
 rmSync(first,{recursive:true});
 const folder=moved(),reclaimed=run("reclaim",folder);expect(reclaimed.status,reclaimed.stderr).toBe(0);
 expect([..."abcde9"].map(letter=>existsSync(object(digest(letter))))).toEqual([false,true,true,true,false,true]);
 expect(readdirSync(folder)).toContain("moved.json");
});

test("named keys select only their entry files written inside the window",()=>{
 const keys=join(scratch,"keys.txt");writeFileSync(keys,[digest("b"),digest("c")].join("\n")+"\n");
 const list=run("list",`--keys=${keys}`,"--until=2026-12-25T00:00:00Z");expect(list.status,list.stderr).toBe(0);
 expect(list.stdout).toContain("entry files 1, unit keys 1, objects named by nothing else 1,");
 expect(list.stdout).toContain("written-since");
 expect(run("list",`--keys=${keys}`).status).not.toBe(0);
});
