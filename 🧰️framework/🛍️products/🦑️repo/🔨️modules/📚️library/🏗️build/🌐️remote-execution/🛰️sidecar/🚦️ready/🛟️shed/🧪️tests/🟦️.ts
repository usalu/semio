import{expect,test}from"bun:test";
import{join}from"node:path";
import{spawnSync}from"node:child_process";
import{createReadyShedV1,readyPeriodicTasksV1,readyShedNoticeV1}from"../🟦️.ts";
import cases from"./🔣️.json"with{type:"json"};

/** 🛟️ Contract: while the host warden sheds load the supervisor pauses its four housekeeping tasks and keeps the memory mirror and the fleet collect pickup, says each change once in both languages, and a failed warden read never pauses anything.
 * @see ../🟦️.ts */
const schemaFile=join(import.meta.dir,"..","..","🧬️schema","🔣️.json");
const oracle=JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),schemaFile,join(import.meta.dir,"🔣️.json")],{encoding:"utf8"}).stdout) as {tasks:Record<string,boolean>[];notices:number;keep:string[];shed:string[]};

test("the periodic tasks of a shedding supervisor equal an independent Python reading of the declared table, and collect pickup is never paused",()=>{
 cases.sequence.forEach((value,index)=>expect(readyPeriodicTasksV1(value),String(value)).toEqual(oracle.tasks[index]!));
 expect(oracle.keep).toEqual(["collect","mirror"]);
 expect(oracle.shed).toEqual(["census","codes","sweep","watermark"]);
 expect(readyPeriodicTasksV1(true).collect&&readyPeriodicTasksV1(true).mirror).toBe(true);
});

test("each change of the shedding state is said once, bilingual, and the tasks follow the state of that tick",()=>{
 const said:string[]=[];let index=0;
 const shed=createReadyShedV1({shedding:()=>cases.sequence[index]!,say:line=>said.push(line)});
 const seen=cases.sequence.map((_value,at)=>{index=at;return shed.tick();});
 expect(seen).toEqual(oracle.tasks);
 expect(said.length).toBe(oracle.notices);
 expect(said[0]).toBe(readyShedNoticeV1(true));
 expect(said[1]).toBe(readyShedNoticeV1(false));
 expect(said[0]).toContain(" / ");
 expect(said[0]).toContain("codes, census, sweep, watermark");
 expect(cases.expectedNotices).toBe(said.length);
});

test("a failed warden read counts as not shedding and the supervisor keeps running everything",()=>{
 let index=0;const said:string[]=[];
 const shed=createReadyShedV1({shedding:()=>{if(cases.throwing[index]!)throw Error("unreadable");return false;},say:line=>said.push(line)});
 const seen=cases.throwing.map((_value,at)=>{index=at;return shed.tick();});
 for(const row of seen)expect(Object.values(row).every(Boolean)).toBe(true);
 expect(said.length).toBe(0);
});
