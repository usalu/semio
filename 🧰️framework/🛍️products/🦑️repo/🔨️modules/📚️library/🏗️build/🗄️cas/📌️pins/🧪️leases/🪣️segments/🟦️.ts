import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readdirSync,rmSync,utimesSync,writeFileSync,statSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {casTransientDirectoryV1,compactCasTransientsV1,dropCasTransientsCacheV1,leaseCasTransientV1,readCasTransientsV1} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

type Segment={name:string;ageMs:number;lines:{digest:number;until:number}[];marker:"none"|"exact"|"stale"};
const python=testPythonV1(),oracle=join(import.meta.dir,"🐍️.py"),digest=(index:number)=>index.toString(16).padStart(64,"0");

const model=()=>{
 const run=Bun.spawnSync([python!,"-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify(fixture)),stdout:"pipe",stderr:"pipe"});
 expect(run.stderr.toString()).toBe("");
 return (JSON.parse(run.stdout.toString()) as {cases:{survivors:string[];inForce:Record<string,number>}[]}).cases;
};

const materialise=(root:string,segments:readonly Segment[],now:number):void=>{
 const directory=casTransientDirectoryV1(root);mkdirSync(directory,{recursive:true});
 for(const segment of segments){
  const path=join(directory,segment.name);
  writeFileSync(path,segment.lines.map((line,at)=>JSON.stringify({d:digest(line.digest),u:now+line.until,a:now-segment.ageMs,h:`op-${segment.name}-${at}`})).join("\n")+"\n");
  const at=(now-segment.ageMs)/1000;utimesSync(path,at,at);
  if(segment.marker!=="none")writeFileSync(path+".end",JSON.stringify({version:1,size:statSync(path).size-(segment.marker==="stale"?1:0),until:now+Math.max(...segment.lines.map(line=>line.until)),lines:segment.lines.length}));
 }
};

const inForce=(leases:ReadonlyMap<string,number>,now:number):Record<string,number>=>Object.fromEntries([...leases].filter(([,until])=>until>now).map(([key,until])=>[String(Number.parseInt(key,16)),until-now]));

test.skipIf(!python)("segments that ended are neither folded nor kept: the compaction keeps exactly the segments of an independent Python model and the leases in force are the same before and after, over 12 seeded segment sets",async()=>{
 const expected=model(),now=Date.now(),exists=async()=>true;
 for(const [index,row] of fixture.cases.entries()){
  const root=mkdtempSync(join(tmpdir(),"segments-"));
  try{
   materialise(root,row.segments as Segment[],now);
   const before=await readCasTransientsV1(root,Number.MAX_SAFE_INTEGER,undefined,now,0);
   expect(inForce(before,now)).toEqual(expected[index]!.inForce);
   dropCasTransientsCacheV1(root);
   await compactCasTransientsV1(root,{transientLeaseMs:row.leaseMs},now,exists);
   expect(readdirSync(casTransientDirectoryV1(root)).filter(name=>name.endsWith(".jsonl")).sort()).toEqual(expected[index]!.survivors);
   expect(readdirSync(casTransientDirectoryV1(root)).filter(name=>name.endsWith(".end")).every(name=>expected[index]!.survivors.includes(name.slice(0,-4)))).toBe(true);
   const after=await readCasTransientsV1(root,Number.MAX_SAFE_INTEGER,undefined,now,0);
   expect(inForce(after,now)).toEqual(expected[index]!.inForce);
  }finally{dropCasTransientsCacheV1(root);rmSync(root,{recursive:true,force:true});}
 }
});

test("a writer that rotates leaves an end marker of the closed segment, the fold skips an ended segment without reading it and the compaction removes it unread",async()=>{
 const root=mkdtempSync(join(tmpdir(),"segments-")),policy={transientLeaseMs:1800000,transientGraceMs:60000,transientSegmentBytes:300},t0=Date.now();
 try{
  for(let index=0;index<8;index++)await leaseCasTransientV1(root,policy,"w1",[digest(index)],t0+index,60000,"a"+index);
  const directory=casTransientDirectoryV1(root),names=readdirSync(directory),segments=names.filter(name=>name.endsWith(".jsonl")),markers=names.filter(name=>name.endsWith(".end"));
  expect(segments.length).toBeGreaterThan(2);expect(markers.length).toBe(segments.length-1);
  const marker=JSON.parse(await Bun.file(join(directory,markers[0]!)).text()) as {version:number;size:number;until:number;lines:number};
  expect(marker.size).toBe(statSync(join(directory,markers[0]!.slice(0,-4))).size);expect(marker.lines).toBeGreaterThan(0);expect(marker.until).toBeGreaterThanOrEqual(t0+60000);
  const later=t0+policy.transientLeaseMs*2+5000;
  dropCasTransientsCacheV1(root);
  const folded=await readCasTransientsV1(root,600000,undefined,later,0);
  expect(folded.size).toBeLessThan(8);expect(folded.size).toBeGreaterThan(0);
  const removed=await compactCasTransientsV1(root,policy,later,async()=>true);
  expect(removed).toBe(8);
  expect(readdirSync(directory)).toEqual([]);
 }finally{dropCasTransientsCacheV1(root);rmSync(root,{recursive:true,force:true});}
});

test("a segment that grew after its end marker was written is read again, and a segment idle for four leases is removed by its modification time without being read",async()=>{
 const root=mkdtempSync(join(tmpdir(),"segments-")),directory=casTransientDirectoryV1(root),now=Date.now(),lease=1800000;
 try{
  mkdirSync(directory,{recursive:true});
  const grown=join(directory,"grown.jsonl"),old=join(directory,"old.jsonl");
  writeFileSync(grown,JSON.stringify({d:digest(1),u:now-3600000,a:now-3700000,h:"op-w"})+"\n");
  writeFileSync(grown+".end",JSON.stringify({version:1,size:statSync(grown).size,until:now-3600000,lines:1}));
  writeFileSync(grown,JSON.stringify({d:digest(1),u:now-3600000,a:now-3700000,h:"op-w"})+"\n"+JSON.stringify({d:digest(2),u:now+600000,a:now,h:"op-w"})+"\n");
  writeFileSync(old,"not even a lease line\n");const at=(now-lease*5)/1000;utimesSync(old,at,at);
  const leases=await readCasTransientsV1(root,Number.MAX_SAFE_INTEGER,undefined,now,0);
  expect(leases.get(digest(2))).toBe(now+600000);
  dropCasTransientsCacheV1(root);
  await compactCasTransientsV1(root,{transientLeaseMs:lease},now,async()=>true);
  expect(readdirSync(directory).sort()).toEqual(["grown.jsonl","grown.jsonl.end"]);
 }finally{dropCasTransientsCacheV1(root);rmSync(root,{recursive:true,force:true});}
});
