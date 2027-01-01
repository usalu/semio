/** 🪚️ Contract: the maintenance trim takes idle lanes down to the pool's declared bounds and nothing that is claimed, live, held, retained or recent; its dry run lists the same lanes and touches nothing. The plans equal the independent Python oracle. */
import{spawnSync}from"node:child_process";
import{existsSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{expect,test}from"bun:test";
import{tryClaimV1}from"../../../../🔒️lock/🟦️.ts";
import{enterLaneV1,lanePathsV1}from"../../../🟦️.ts";
import{markCarriedLaneV1,trimWorkerLanesV1}from"../🟦️.ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import vectors from"./🔣️.json"with{type:"json"};

type Facts=Readonly<{workspace?:string;claimed?:boolean;held?:boolean;owner?:string;bytes?:number;unflavoured?:boolean}>;
function lanesOf(rows:readonly[string,number,Facts][]){
 const units=join(realpathSync(mkdtempSync(join(tmpdir(),"semio-lane-trim-"))),"u"),claims:{release():void}[]=[],now=Date.now();
 for(const[id,hours,facts]of rows){
  enterLaneV1(units,id,facts.owner===undefined?undefined:{session:facts.owner,agent:facts.owner},[facts.owner??id],facts.unflavoured?undefined:"p",facts.workspace).release();
  const paths=lanePathsV1(units,id),used=now-hours*3600000;
  writeFileSync(paths.metadata,JSON.stringify({...JSON.parse(readFileSync(paths.metadata,"utf8")),usedMs:used,...facts.held?{holdUntilMs:now+600000}:{}}));utimesSync(paths.metadata,used/1000,used/1000);
  if(facts.bytes!==undefined)writeFileSync(join(paths.base,"lane.size"),JSON.stringify({bytes:facts.bytes,incrementalBytes:0,measuredMs:now}));
  if(facts.claimed)claims.push(tryClaimV1(join(units,"k"),"lane-"+id)!);
 }
 return{units,left:()=>readdirSync(join(units,"l")).sort(),close(){for(const claim of claims)claim.release();rmSync(join(units,".."),{recursive:true,force:true});}};
}

test("the plans equal the independent oracle and both languages say every reason",()=>{
 expect(spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py")]).status).toBe(0);
 expect(Object.keys(schema.messages.de).sort()).toEqual(Object.keys(schema.messages.en).sort());
},60000);

for(const row of vectors.cases)test(`trim: ${row.name}`,async()=>{
 const at=lanesOf(row.lanes as never),lines:string[]=[],all=row.lanes.map(lane=>lane[0]as string).sort(),options={units:at.units,quotaBytes:row.quotaBytes,say:(line:string)=>lines.push(line)};
 try{
  const planned=await trimWorkerLanesV1("/unused",undefined,{...options,dryRun:true});
  expect(planned.removed.map(lane=>lane.id).sort()).toEqual(row.removed);expect(at.left()).toEqual(all);
  expect([...planned.removed,...planned.stayed].every(lane=>typeof lane.bytes==="number"&&lane.lastUsedMs>0&&lane.reason in schema.messages.en)).toBe(true);
  lines.length=0;const done=await trimWorkerLanesV1("/unused",undefined,options);
  expect(done.removed.map(lane=>lane.id).sort()).toEqual(row.removed);expect(done.stayed.map(lane=>lane.id).sort()).toEqual(all.filter(id=>!row.removed.includes(id as never)));
  expect(at.left()).toEqual(all.filter(id=>!row.removed.includes(id as never)));expect(lines.length).toBe(all.length);
 }finally{at.close();}
},60000);

test("a lane a process holds stays and a cancelled trim removes nothing",async()=>{
 const rows=[1,2,3,4,5,6].map(index=>[`p0000${index}`,101-index,{workspace:"w"}]as[string,number,Facts]),at=lanesOf(rows),live=enterLaneV1(at.units,"p00001");
 try{
  await expect(trimWorkerLanesV1("/unused",AbortSignal.abort(),{units:at.units,quotaBytes:1e9})).rejects.toThrow();
  expect(at.left().length).toBe(6);
  const done=await trimWorkerLanesV1("/unused",undefined,{units:at.units,quotaBytes:1e9,say:()=>{}});
  expect(done.removed.map(lane=>lane.id)).not.toContain("p00001");expect(done.stayed.find(lane=>lane.id==="p00001")?.reason).toBe("claimed");expect(existsSync(lanePathsV1(at.units,"p00001").base)).toBe(true);
 }finally{live.release();at.close();}
},60000);

test("a lane of a carried job goes once the job is over, however recent and few; while the job runs, claimed or without a mark it stays",async()=>{
 const rows=[1,2,3,4,5].map(index=>[`p0000${index}`,0,{}]as[string,number,Facts]),at=lanesOf(rows);
 expect(markCarriedLaneV1(at.units,"p00001",true)).toBe(true);expect(markCarriedLaneV1(at.units,"p00002")).toBe(true);
 const orphan=join(lanePathsV1(at.units,"p00003").base,schema.carriedMark);expect(markCarriedLaneV1(at.units,"p00003")).toBe(true);
 writeFileSync(orphan,JSON.stringify({...JSON.parse(readFileSync(orphan,"utf8")),startMs:1}));
 markCarriedLaneV1(at.units,"p00005",true);const claim=tryClaimV1(join(at.units,"k"),"lane-p00005")!,options={units:at.units,quotaBytes:1e12,say:()=>{}};
 try{
  const planned=await trimWorkerLanesV1("/unused",undefined,{...options,dryRun:true});
  expect(planned.removed.map(lane=>[lane.id,lane.reason])).toEqual([["p00001","carried"],["p00003","carried"]]);expect(at.left().length).toBe(5);
  await trimWorkerLanesV1("/unused",undefined,options);expect(at.left()).toEqual(["p00002","p00004","p00005"]);
 }finally{claim.release();at.close();}
},60000);
