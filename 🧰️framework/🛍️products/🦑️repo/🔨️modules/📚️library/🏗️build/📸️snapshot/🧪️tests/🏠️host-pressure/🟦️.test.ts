import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import vectors from "./vectors.json";
import policy from "../../🔣️.json" with {type:"json"};
import {snapshotLeaseTakeV1} from "../../🔒️lease/🟦️.ts";
import {snapshotPruneBackingV1} from "../../🪨️lane-store/🟦️.ts";

const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};

test("host pressure retires the idle lanes of a hosted image beyond the newest ones, never a leased lane, with an independent oracle",async()=>{
 const oracle=spawnSync("python3",["-I","-c",`import json,sys\nr=json.load(sys.stdin)\nout=[]\nfor v in r:\n  ls=sorted(v["lanes"],key=lambda l:l["hours"])\n  keep={l["name"] for l in ls[:v["recent"]]}\n  out.append(sorted(l["name"] for l in ls if v["hosted"] and l["name"] not in keep and not l["leased"] and l["hours"]*3600000>=v["quietMs"]))\nprint(json.dumps(out))`],{input:JSON.stringify(vectors),encoding:"utf8"});
 expect(oracle.status).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual(vectors.map(row=>[...row.gone].sort()));
 for(const row of vectors){
  const directory=mkdtempSync(join(tmpdir(),"semio-hosted-")),base=join(directory,"o","s"),held:(()=>void)[]=[];
  try{
   for(const lane of row.lanes){
    write(base,`${lane.name}/marker`,lane.name);write(base,`${lane.name}.lane.json`,'{"generation":1}');
    const at=new Date(Date.now()-lane.hours*3600_000);utimesSync(join(base,`${lane.name}.lane.json`),at,at);
    if(lane.leased){const release=await snapshotLeaseTakeV1(base,lane.name,policy.storage.lockSuffix,process.pid,false);expect(release).toBeDefined();held.push(release!);}
   }
   for(const sidecar of row.protected??[]){
    write(base,`${sidecar.name}/marker`,sidecar.name);
    const at=new Date(Date.now()-sidecar.hours*3600_000);utimesSync(join(base,sidecar.name),at,at);
   }
   const devices:Record<string,number>={[base]:row.hosted?2:3,"/host":1,"/mount":2,"/image":1};
   mkdirSync(join(directory,"host"),{recursive:true});
   const gone=await snapshotPruneBackingV1(base,join(directory,"host"),Date.now(),{targetAvailableBytes:100,quietMs:row.quietMs,availableBytes:()=>0},{recent:row.recent,hosted:[{mount:"/mount",backing:"/image"}],device:path=>path===base?devices[base]:path===join(directory,"host")?1:devices[path]});
   expect([...gone].sort(),row.name).toEqual([...row.gone].sort());
   for(const sidecar of row.protected??[])expect(existsSync(join(base,sidecar.name,"marker")),sidecar.name).toBe(true);
   for(const lane of row.lanes)expect(existsSync(join(base,lane.name)),`${row.name}: ${lane.name}`).toBe(!row.gone.includes(lane.name));
  }finally{for(const release of held)release();rmSync(directory,{recursive:true,force:true});}
 }
});
