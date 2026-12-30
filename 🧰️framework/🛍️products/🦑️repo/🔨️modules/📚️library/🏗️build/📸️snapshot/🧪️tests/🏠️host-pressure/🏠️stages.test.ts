import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {preparePersistentPhysicalLockV1} from "../../../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {snapshotPruneStagesV1} from "../../🪨️lane-store/🟦️.ts";

const rows=[
 {name:"st-agent-aaaaaa",hours:9,held:false},
 {name:"st-agent-bbbbbb",hours:2,held:false},
 {name:"st-agent-cccccc",hours:6,held:true},
 {name:"st-agent-dddddd",hours:0.2,held:false},
 {name:"st-agent-eeeeee",hours:5,held:false},
 {name:"st-agent-ffffff",hours:1,held:false}
];
const recent=2,idleHours=0.5;

test("idle stage overlays beyond the most recent ones are retired, a held writer lock keeps its overlay, with an independent oracle",async()=>{
 const oracle=spawnSync("python3",["-I","-c",`import json,sys\nr=json.load(sys.stdin)\nls=sorted(r["rows"],key=lambda l:l["hours"])\nprint(json.dumps(sorted(l["name"] for l in ls[r["recent"]:] if l["hours"]>=r["idle"] and not l["held"])))`],{input:JSON.stringify({rows,recent,idle:idleHours}),encoding:"utf8"});
 expect(oracle.status).toBe(0);
 const expected=JSON.parse(oracle.stdout) as string[];
 expect(expected).toEqual(["st-agent-aaaaaa","st-agent-bbbbbb","st-agent-eeeeee"]);
 const home=mkdtempSync(join(tmpdir(),"semio-stages-")),folder=join(home,"l","3f08"),stageRoot=join(home,"stages"),held=[] as (()=>void)[];
 try{
  for(const row of rows){
   mkdirSync(join(folder,row.name,"sub"),{recursive:true});writeFileSync(join(folder,row.name,"sub","file"),"x");writeFileSync(join(folder,row.name+".sync.json"),"{}");writeFileSync(join(folder,row.name+".lock"),"");mkdirSync(join(folder,row.name+".real","✏️s"),{recursive:true});
   const at=new Date(Date.now()-row.hours*3600_000);for(const path of [row.name+".sync.json",row.name+".lock",row.name+".real",row.name])utimesSync(join(folder,path),at,at);
   if(row.held){const writer=preparePersistentPhysicalLockV1(join(folder,row.name+".lock"));expect(writer.tryLock("exclusive")).toBe(true);held.push(writer.close);}
  }
  const gone=await snapshotPruneStagesV1(folder,Date.now(),{idleMs:idleHours*3600_000,recent,stageRoot,owners:()=>new Set(),live:()=>undefined,write:()=>{}});
  expect([...gone].sort()).toEqual(expected);
  for(const row of rows){
   const removed=expected.includes(row.name);
   expect(existsSync(join(folder,row.name)),row.name).toBe(!removed);
   expect(existsSync(join(folder,row.name+".sync.json")),row.name).toBe(!removed);
   expect(existsSync(join(folder,row.name+".lock")),row.name).toBe(!removed);
   expect(existsSync(join(folder,row.name+".real")),row.name).toBe(!removed);
  }
 }finally{for(const release of held)release();rmSync(home,{recursive:true,force:true});}
});
