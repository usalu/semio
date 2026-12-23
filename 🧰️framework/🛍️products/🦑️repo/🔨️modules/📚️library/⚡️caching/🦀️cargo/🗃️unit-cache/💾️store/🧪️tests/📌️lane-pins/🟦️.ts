import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {basename,dirname,join} from "node:path";
import {ownProcessIdentityV1} from "../../../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {pinnedUnitEntriesV1} from "../../../../../../🏗️build/🗄️cas/🫂️holders/eviction.ts";
import {collectCasV1} from "../../../../../../🏗️build/🗄️cas/🧹️collector/🟦️.ts";
import {resetCasHeldCacheV1} from "../../../../../../🏗️build/🗄️cas/🫂️holders/🟦️.ts";
import {CAS_POLICY_V1,type CasPolicyV1} from "../../../../../../🏗️build/🗄️cas/🧬️schema/🟦️.ts";
import {UNIT_CACHE_POLICY_V1} from "../../../🔏️key/🟦️.ts";
import {pinDirectoryV1,pinUnitV1,pruneEntriesV1,publishUnitV1} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

/** 📌️ Contract: the capacity eviction of the host store never takes a unit that a build lane produced or looked up, however far the store is over its cap, also when the wrapper runs under a label that is no lane of the pool (a component build), and the pins of a lane expire after `pins.ttlMilliseconds`.
 * @see ../../../../../../🏗️build/🗄️cas/🫂️holders/eviction.ts */
const made:string[]=[],directory=(label:string)=>{const path=mkdtempSync(join(tmpdir(),"pins-"+label+"-"));made.push(path);return path;};
afterAll(()=>{for(const path of made)rmSync(path,{recursive:true,force:true});});
const MIB=1024*1024;

test("the units of a lane survive the capacity eviction and its pins expire",async()=>{
 const cas=directory("cas"),root=directory("root"),out=directory("out"),previous={cas:process.env.SEMIO_CAS_ROOT,lane:process.env.SEMIO_UNIT_CACHE_LANE,laneRoot:process.env.SEMIO_UNIT_CACHE_LANE_ROOT};process.env.SEMIO_CAS_ROOT=cas;
 try{
  const live=join(root,UNIT_CACHE_POLICY_V1.layout.lanes,fixture.lane,UNIT_CACHE_POLICY_V1.layout.live);mkdirSync(live,{recursive:true});writeFileSync(join(live,"holder"),JSON.stringify({...ownProcessIdentityV1(),startedMs:1}));
  const lane=dirname(live);writeFileSync(join(lane,UNIT_CACHE_POLICY_V1.layout.builds),JSON.stringify({version:1,startedMs:[fixture.build,1]}));
  const keys=fixture.units.map((_,index)=>index.toString(16).padStart(64,"b"));
  for(const [index,unit] of fixture.units.entries()){
   const metadata=join(out,unit.crate+".rmeta"),listing=join(out,unit.crate+".d"),source=join(out,unit.crate+".rs");
   writeFileSync(metadata,Buffer.alloc(MIB,index+1));writeFileSync(source,`pub fn ${unit.crate}(){}\n`);writeFileSync(listing,`${listing}: ${source}\n`);
   if(unit.lane){process.env.SEMIO_UNIT_CACHE_LANE=unit.label??fixture.lane;process.env.SEMIO_UNIT_CACHE_LANE_ROOT=lane;}else{delete process.env.SEMIO_UNIT_CACHE_LANE;delete process.env.SEMIO_UNIT_CACHE_LANE_ROOT;}
   expect(publishUnitV1(root,{key:keys[index]!,crate:unit.crate,cwd:out,outDir:out,laneRoot:undefined,outputs:[metadata,listing],stdout:"",stderr:"",stampDirectory:undefined}),unit.crate).toBeDefined();
  }
  const old=new Date(1_000_000);for(const shard of readdirSync(join(cas,"v1","o")))for(const object of readdirSync(join(cas,"v1","o",shard)))utimesSync(join(cas,"v1","o",shard,object),old,old);
  const policy:CasPolicyV1={...CAS_POLICY_V1,capBytes:fixture.capMebibytes*MIB,holderProtectedShare:0,minAgeMs:0,areas:[],touchGranularityMs:0};
  resetCasHeldCacheV1();
  await collectCasV1({root:cas,policy});
  const kept=fixture.units.filter((_,index)=>existsSync(join(root,"e",keys[index]!.slice(0,2),keys[index]!))).map(unit=>unit.crate).sort();
  expect(kept).toEqual(fixture.kept);
  expect(readdirSync(pinDirectoryV1(root))).toEqual([`${fixture.lane}.${fixture.build}.jsonl`]);
  pruneEntriesV1(root,Date.now()+UNIT_CACHE_POLICY_V1.pins.ttlMilliseconds+60000);
  expect(readdirSync(pinDirectoryV1(root))).toEqual([]);
 }finally{
  if(previous.cas===undefined)delete process.env.SEMIO_CAS_ROOT;else process.env.SEMIO_CAS_ROOT=previous.cas;
  if(previous.lane===undefined)delete process.env.SEMIO_UNIT_CACHE_LANE;else process.env.SEMIO_UNIT_CACHE_LANE=previous.lane;
  if(previous.laneRoot===undefined)delete process.env.SEMIO_UNIT_CACHE_LANE_ROOT;else process.env.SEMIO_UNIT_CACHE_LANE_ROOT=previous.laneRoot;
 }
},60000);

test.each(fixture.reading)("$name",row=>{
 const root=directory("reading"),layout=UNIT_CACHE_POLICY_V1.layout,key=(letter:string)=>letter.repeat(64);
 for(const [lane,state] of Object.entries(row.lanes as Record<string,{live:boolean}>)){
  const live=join(root,layout.lanes,lane,layout.live);mkdirSync(live,{recursive:true});
  if(state.live)writeFileSync(join(live,"holder"),JSON.stringify({...ownProcessIdentityV1(),startedMs:1}));
 }
 for(const [session,letters] of Object.entries(row.pins as Record<string,string[]>))for(const letter of letters)pinUnitV1(root,session,key(letter));
 const entries=["a","b"].map(letter=>({holder:"h",file:join(root,layout.entries,key(letter).slice(0,2),key(letter),"v.json")}));
 const pinned=pinnedUnitEntriesV1({holders:[{kind:"unit-cache",root,holder:"h"} as never],entries},Date.now(),row.pressed);
 expect([...pinned].map(file=>basename(dirname(file))[0]).sort()).toEqual(row.pinned);
});
