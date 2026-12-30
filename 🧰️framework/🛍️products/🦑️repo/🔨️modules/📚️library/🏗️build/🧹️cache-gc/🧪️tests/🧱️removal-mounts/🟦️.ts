/** 🧱️ Contract: a collection keeps and names a unit that contains a mount point or a creator claim of a native image, in every place it removes from (retired roots, declared quiet units; an undeclared entry is only named, whatever lies in it); a mount table that cannot be read keeps every directory; a removal stays on its device, never follows a directory exchanged for a link and ends at a creator claim. The collection is the real one, the mount table and the device are doubles. A Python model decides the same cases.
 * @see ./🔣️.json, ../../🏃️runner/🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,realpathSync,renameSync,rmSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {cacheRunnerPortsV1,collectCacheV1,removeCacheTreeV1} from "../../🏃️runner/🟦️.ts";
import {readCacheLedgerV1} from "../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import fixtures from "./🔣️.json" with {type:"json"};

const python=testPythonV1()??"python3",purpose={en:"fixture",de:"fixture"};
const model=`
import json,sys
row,units=json.load(sys.stdin)
if "event" in row:
    disturbed=row["event"]!="none"
    print(json.dumps({"refused":disturbed,"tree":"kept" if disturbed else "removed","outside":"kept"}))
else:
    def kept(kind):
        if kind=="claim" or kind=="claimed-inside" or row["claim"]=="unreadable": return True
        if kind=="claimed-beside": return True
        if row["table"]=="unreadable": return kind!="file"
        return kind=="mounted"
    print(json.dumps({name:"kept" if kept(kind) else "removed" for name,kind in units.items()}))
`;
const decided=(row:object):unknown=>{const answer=spawnSync(python,["-I","-c",model],{input:JSON.stringify([row,fixtures.units]),encoding:"utf8",timeout:20000});expect(answer.status,answer.stderr).toBe(0);return JSON.parse(answer.stdout);};
const scratch=(prefix:string):string=>{const base=process.env.SEMIO_TEST_ARTIFACT_DIR||tmpdir();mkdirSync(base,{recursive:true});return realpathSync(mkdtempSync(join(base,prefix)));};
const ledger=readCacheLedgerV1({version:1,roots:{repository:{directory:"r/cache",maximumBytes:1,undeclaredUnusedAgeMs:1,undeclaredQuietMs:0,ignored:[]},native:{directory:".cache",maximumBytes:1,undeclaredUnusedAgeMs:1,undeclaredQuietMs:0,ignored:[]},rust:{directory:".r",maximumBytes:0,undeclaredUnusedAgeMs:1,undeclaredQuietMs:0,ignored:[]}},areas:[{id:"go",root:"repository",kind:"tree",directory:"go",budget:{bytes:1},collect:{unusedAgeMs:1,quietMs:0,custody:"quiet"},writers:["fixture"],purpose}],retirements:[{root:"repository",directory:"old",quietMs:0,reason:purpose}]},{});

for(const row of fixtures.collections)test(row.id,async()=>{
 expect(decided(row)).toEqual(row.expected);
 for(const language of["en","de"]as const){
  const workspace=scratch("removal-mounts-"),lines:string[]=[],points:string[]=[],old=new Date(0);
  try{
   for(const place of Object.values(fixtures.places)){
    const base=join(workspace,...place.split("/"));mkdirSync(base,{recursive:true});
    for(const[name,kind]of Object.entries(fixtures.units)){
     const unit=join(base,name);
     if(kind==="file"){writeFileSync(unit,"x");utimesSync(unit,old,old);continue;}
     if(kind==="claim"){writeFileSync(unit,row.claim==="unreadable"?"{\n":JSON.stringify({version:1,request:{directory:join(base,"beside")},stage:"declared"})+"\n");utimesSync(unit,old,old);continue;}
     const inner=join(unit,"m","deep");mkdirSync(inner,{recursive:true});writeFileSync(join(inner,"file"),"x");
     if(kind==="mounted")points.push(join(unit,"m"));
     if(kind==="claimed-inside")writeFileSync(join(unit,"m",".native-birth-"+"b".repeat(32)+".jsonl"),"{\n");
     for(const path of[join(inner,"file"),inner,join(unit,"m"),unit])utimesSync(path,old,old);
    }
   }
   const ports=cacheRunnerPortsV1({signal:new AbortController().signal,now:()=>Date.now()+60_000,progress:async()=>{},exclusive:async()=>({release(){}}),strays:async()=>[],mountPoints:async()=>{if(row.table==="unreadable")throw Error("unreadable");return points;}});
   await collectCacheV1(workspace,ledger,{dryRun:false,only:new Set(["undeclared","retired","go"]),reclaimBytes:1_073_741_824},ports,{language,write:line=>lines.push(line)},{});
   for(const[at,place]of Object.entries(fixtures.places)){
    const base=join(workspace,...place.split("/")),seen=Object.fromEntries(Object.keys(fixtures.units).map(name=>[name,existsSync(join(base,name))?"kept":"removed"]));
    const named=fixtures.namedOnly.includes(at);
    expect(seen,at+" ("+language+")\n"+lines.join("\n")).toEqual(named?Object.fromEntries(Object.keys(fixtures.units).map(name=>[name,"kept"])):row.expected);
    for(const[name,kind]of Object.entries(fixtures.units))if(!named&&kind==="mounted"&&row.table==="read"&&row.claim!=="unreadable")expect(lines.join("\n")).toContain("mount:"+join(base,name,"m"));
   }
   const said=lines.join("\n");
   expect(said).toContain(row.claim==="unreadable"?"native-claims-unreadable":"native-creator-claim");
   if(row.table==="unreadable")expect(said).toContain("mount:unavailable");
   expect(said).toContain(language==="en"?"in use (":"in Benutzung (");
  }finally{rmSync(workspace,{recursive:true,force:true});}
 }
},60_000);

for(const row of fixtures.removals)test(row.id,async()=>{
 expect(decided(row)).toEqual(row.expected);
 const directory=scratch("removal-walk-"),above=join(directory,"above"),unit=join(above,"unit"),child=join(unit,"child"),outside=join(directory,"outside");
 mkdirSync(child,{recursive:true});mkdirSync(outside);for(const file of[join(unit,"own"),join(child,"local"),join(outside,"sentinel"),join(outside,"own"),join(outside,"local")])writeFileSync(file,"x");
 let time=0,steps=0,looks=0;
 if(row.event==="directory becomes a link between batches"){rmSync(child,{recursive:true});for(let index=0;index<40;index++)for(const at of[unit,outside])writeFileSync(join(at,"many-"+index),"x");}
 const exchange=(at:string):void=>{renameSync(at,join(directory,"moved"));symlinkSync(outside,at);};
 const swap=(at:string):void=>{renameSync(at,join(directory,"moved"));renameSync(outside,at);others.push(at);},others=[outside];
 const ports=cacheRunnerPortsV1({signal:new AbortController().signal,now:()=>time+=1_000_000,exclusive:async()=>({release(){}}),progress:async()=>{
  steps++;
  if(row.event==="child becomes a link"&&steps===2)exchange(child);
  if(row.event==="listed directory becomes a link"&&steps===2)exchange(unit);
  if(row.event==="child becomes another directory"&&steps===2)swap(child);
  if(row.event==="tree becomes another directory"&&steps===2)swap(unit);
  if(row.event==="folder above becomes a link"&&steps===2){mkdirSync(join(outside,"unit","child"),{recursive:true});for(const name of ["own",join("child","local")])writeFileSync(join(outside,"unit",name),"x");exchange(above);}
  if(row.event==="directory becomes a link between batches"&&steps===2)exchange(unit);
  if(row.event==="claim appears"&&steps===2)writeFileSync(join(child,".native-birth-"+"c".repeat(32)+".jsonl"),"{\n");
 },deviceOf:(at,device)=>{if(row.event==="directory becomes a link while listed"&&at===unit&&++looks===2)exchange(unit);return row.event==="child on another device"&&at===child?device+1:device;}});
 try{
  let said="";await removeCacheTreeV1(unit,ports,"fixture").catch(error=>{said=String((error as Error).message);});
  expect({refused:said!=="",tree:existsSync(unit)?"kept":"removed",outside:["sentinel","own","local",...row.event==="directory becomes a link between batches"?Array.from({length:40},(_,index)=>"many-"+index):[]].every(name=>existsSync(join(others.at(-1)!,name)))&&(row.event!=="folder above becomes a link"||["own",join("child","local")].every(name=>existsSync(join(outside,"unit",name))))?"kept":"removed"}).toEqual(row.expected);
  if(row.expected.refused){expect(said).toContain(unit);expect(said).toContain(" / ");}
 }finally{rmSync(directory,{recursive:true,force:true});}
});
