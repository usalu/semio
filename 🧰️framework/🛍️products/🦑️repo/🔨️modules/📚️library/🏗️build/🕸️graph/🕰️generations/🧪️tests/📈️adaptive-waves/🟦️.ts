/** 📈️ Contract: every wave costs a fixed time of the whole graph whatever its size, so the next wave is as many owners as the budget left after that fixed time holds at the measured time per owner, bounded by a growth factor, the maximum and the base (a wave that re-infers most of its owners follows its measured time instead of collapsing to the base); a later wave of one build keeps the tagged test and policy owners the first wave discovered. The cases are language-agnostic data in `./🔣️.json`, evaluated by the independent Python model `./🐍️.py`. */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createHash} from "node:crypto";
import {mkdtempSync,realpathSync,rmSync} from "node:fs";
import {writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import Ajv from "ajv";
import fixture from "./🔣️.json";
import fixtureSchema from "./🧬️schema/🔣️.json";
import repairFixture from "./🩹️repair.json";
import repairSchema from "./🧬️schema/🩹️repair.json";
import {GENERATION_POLICY_V1,createFrontierV1,createGenerationStoreV1,type GenerationComputeSpecV1} from "../../🟨️.mjs";
import {absorbedWaveChangesV1,nextOwnerWaveV1} from "../../📈️owner-wave/🟨️.mjs";
import {shapeComputeResultV1} from "../../🔌️load/🟨️.mjs";
import {IDENTITY,IMPLEMENTATION,createMemoryFilePort,createWorld,ringFiles,seed} from "../🏃️world/🟦️.ts";

const BASE=GENERATION_POLICY_V1.ownerWave,scratch=()=>mkdtempSync(join(realpathSync(tmpdir()),"graph-adaptive-waves-")),sleep=(ms:number)=>new Promise(resolve=>setTimeout(resolve,ms));
const edit=async(dir:string,count:number)=>{await sleep(20);for(let at=1;at<=count;at++)await writeFile(join(dir,`pkg/p${at}/src/index.ts`),`import "@syn/p${at+1}";\nexport const waved=${at};\n`);};

test("the fixture is closed under its schema",()=>{expect(new Ajv({strict:true}).validate(fixtureSchema,fixture)).toBe(true);});

for(const condition of repairFixture.cases)test("targeted repair archive index "+condition,async()=>{
 expect(new Ajv({strict:true}).validate(repairSchema,repairFixture)).toBe(true);
 const {affected,retained}=repairFixture,root="/memory/repair-waves",memory=createMemoryFilePort(),names=Array.from({length:affected+retained},(_,index)=>"p"+String(index).padStart(4,"0"));
 const digest=(value:string)=>createHash("sha256").update(value).digest("hex");
 let indexPath="",verifiedReads=0,waves=0,checked=0;
 const fs={...memory.port,read:async(path:string)=>{if(path===indexPath)verifiedReads++;return memory.port.read(path);}};
 const store=createGenerationStoreV1({root,fs,holds:async()=>true,resources:{facts:"facts"}});
 const membership=async()=>({digest:digest("membership"),frontier:createFrontierV1({directories:[],members:[],capturedAt:0}),changes:[]});
 const compute=async(spec:GenerationComputeSpecV1)=>{
  if(!spec.cold){
   waves++;expect((await store.read())!.pointer.manifest).toBeNull();
   if(spec.owners.includes(names[affected-1]!)){
    if(condition==="missing at patch")await memory.port.remove(indexPath);
    if(condition==="altered at patch")await memory.port.write(indexPath,Buffer.from("altered archive"));
   }
  }
  return{owners:(spec.cold?names:spec.owners).map(name=>({name,root:name,kind:"project" as const,node:{name},edges:[],targets:[],rows:[{kind:"file",path:name+"/f",fact:{size:1}}]})),env:{digest:digest("env"),parts:{owners:[],packages:[],modules:[],workspaces:[],lock:null,taxonomy:digest("env")},rows:[]}};
 };
 const options={identity:IDENTITY,implementation:IMPLEMENTATION,membership,compute};
 const first=await store.refresh(options);
 indexPath=join(root,GENERATION_POLICY_V1.indexes,first.current.manifest!.factIndex+".facts.br");
 await store.invalidate({reason:"closure-missing",expected:first.current.pointer});
 const tombstone=(await store.read())!.pointer,repair={generation:tombstone.generation,parent:tombstone.parent!,receipt:digest("receipt"),owners:names.slice(0,affected)};
 const result=await store.refresh({...options,repair,qualify:async()=>{checked++;}}).then(value=>({published:Number(value.published),refusal:null}),(error:Error&{code?:string})=>({published:0,refusal:error.code??error.name}));
 using oracle=new Database(":memory:");
 const expected=oracle.query(`WITH RECURSIVE w(offset) AS (VALUES (0) UNION ALL SELECT offset+?1 FROM w WHERE offset+?1<?2)
  SELECT COUNT(*) AS waves, 2 AS verifiedReads, ?3 AS checked, ?3 AS published,
         CASE WHEN ?3=0 THEN 'GENERATION_CLOSURE_REPAIR_UNQUALIFIED' END AS refusal FROM w`).get(BASE,affected,Number(condition==="unchanged"));
 expect<unknown>({waves,verifiedReads,checked,...result}).toEqual(expected);
 if(result.published)expect((await store.read())!.manifest!.owners[names.at(-1)!]).toEqual(first.current.manifest!.owners[names.at(-1)!]);
 else expect((await store.read())!.pointer).toEqual(tombstone);
});

const here=dirname(fileURLToPath(import.meta.url)),python=testPythonV1();
const model=()=>JSON.parse(Bun.spawnSync([python!,"-I",join(here,"🐍️.py"),join(here,"🔣️.json")]).stdout.toString()) as {waves:number[];absorbed:string[][]};

test("the policy declares the budget, the maximum and both growths, and the fixture states the same numbers",()=>{
 const {ownerWave,ownerWaveMaximum,ownerWaveGrowth,ownerWaveGrowthInferring,ownerWaveBudgetMilliseconds}=GENERATION_POLICY_V1;
 expect(fixture.policy).toEqual({ownerWave,ownerWaveMaximum,ownerWaveGrowth,ownerWaveGrowthInferring,ownerWaveBudgetMilliseconds});
 expect(BASE).toBe(48);expect(ownerWaveGrowthInferring).toBe(2);
});

test("the base wave holds a round of every farm the plan can grant",()=>{expect(BASE).toBeGreaterThanOrEqual(9);});

test("the independent model agrees with the fixture, row by row",()=>{
 expect(python,"python3 is required for the independent model").toBeTruthy();
 const expected=model();
 expect(expected.waves).toEqual(fixture.cases.map(row=>row.expected));
 expect(expected.absorbed).toEqual(fixture.absorbed.map(row=>row.expected));
});

for(const row of fixture.cases)test(row.name,()=>{
 const given=row as {inferred?:number;basisPoints?:number;variableMilliseconds?:number};
 expect(nextOwnerWaveV1({size:row.size,elapsedMilliseconds:row.elapsedMilliseconds,inferred:given.inferred,basisPoints:given.basisPoints,variableMilliseconds:given.variableMilliseconds})).toBe(row.expected);
});

for(const row of fixture.absorbed)test(row.name,()=>{expect(absorbedWaveChangesV1(row.paths,row.waves)).toEqual(row.expected);});

test("no wave collapses below the base and none exceeds the maximum on a grid, whatever it inferred",()=>{
 for(const size of [9,48,63,96,500,960])for(const elapsed of [0,1000,300000,900000,5000000])for(const variable of [undefined,0,elapsed/2,elapsed*3])for(const inferred of [undefined,0,size/4,size/4+1,size])for(const basisPoints of [undefined,2500,5000]){
  const next=nextOwnerWaveV1({size,elapsedMilliseconds:elapsed,inferred,variableMilliseconds:variable,basisPoints});
  expect(next).toBeGreaterThanOrEqual(Math.max(1,Math.floor(BASE*(basisPoints??10000)/10000)));
  expect(next).toBeLessThanOrEqual(Math.max(Math.floor(BASE*(basisPoints??10000)/10000),Math.floor(GENERATION_POLICY_V1.ownerWaveMaximum*(basisPoints??10000)/10000)));
 }
});

const COUNT=BASE*7+5;
test("waves that report no inference grow, and the final generation holds every owner once",async()=>{
 const dir=scratch();
 try{
  await seed(dir,ringFiles(COUNT+3));
  const world=createWorld(dir,{computeWrap:compute=>async(spec,signal)=>({...await compute(spec,signal),inferred:0})});
  await world.refresh();
  const before=(await world.store.read())!.pointer.generation;
  await edit(dir,COUNT);
  world.log.length=0;
  const result=await world.refresh();
  expect(result.published).toBe(true);expect(result.computed).toBe(COUNT);
  expect(world.log.map(entry=>entry.full.length)).toEqual([BASE,BASE*4,COUNT-BASE*5]);
  expect((await world.store.read())!.pointer.generation-before).toBe(1);
  expect(new Set(world.log.flatMap(entry=>entry.full)).size).toBe(COUNT);
 }finally{rmSync(dir,{recursive:true,force:true});}
});

test("waves that report no information keep the base wave",async()=>{
 const dir=scratch();
 try{
  await seed(dir,ringFiles(COUNT+3));
  const world=createWorld(dir);
  await world.refresh();
  await edit(dir,COUNT);
  world.log.length=0;
  await world.refresh();
  expect(world.log.map(entry=>entry.full.length)).toEqual([BASE,BASE,BASE,BASE,BASE,BASE,BASE,5]);
 }finally{rmSync(dir,{recursive:true,force:true});}
});

test("a wave that inferred most of its projects does not collapse to the base wave: the next wave takes everything that is left",async()=>{
 const dir=scratch();
 try{
  await seed(dir,ringFiles(COUNT+3));
  let wave=0;
  const world=createWorld(dir,{computeWrap:compute=>async(spec,signal)=>({...await compute(spec,signal),inferred:++wave===2?spec.owners.length:0})});
  await world.refresh();wave=0;
  await edit(dir,COUNT);
  world.log.length=0;
  await world.refresh();
  expect(world.log.map(entry=>entry.full.length)).toEqual([BASE,BASE*4,COUNT-BASE*5]);
 }finally{rmSync(dir,{recursive:true,force:true});}
});

test("the elapsed time of a wave decides how far the next one grows",async()=>{
 const dir=scratch();
 try{
  await seed(dir,ringFiles(COUNT+3));
  let clock=0;
  const world=createWorld(dir,{now:()=>clock,computeWrap:compute=>async(spec,signal)=>{const result=await compute(spec,signal);clock+=300000;return {...result,inferred:0};}});
  await world.refresh();clock=0;
  await edit(dir,COUNT);
  world.log.length=0;
  await world.refresh();
  expect(world.log.map(entry=>entry.full.length)).toEqual([BASE,BASE*3,COUNT-BASE*4]);
 }finally{rmSync(dir,{recursive:true,force:true});}
});

test("every wave carries the seconds of its stages, the stages of the part included, and the last one those of the publication",async()=>{
 const dir=scratch();
 try{
  await seed(dir,ringFiles(COUNT+3));
  const world=createWorld(dir,{computeWrap:compute=>async(spec,signal)=>({...await compute(spec,signal),inferred:0,phases:{setup:7,projects:11,tail:3}})});
  await world.refresh();
  await edit(dir,COUNT);
  const told:{done:number;total:number;phases?:Record<string,number>}[]=[];
  await world.refresh({published:(_generation:number,info:{done:number;total:number;phases?:Record<string,number>})=>{told.push(info);},wave:info=>{told.push(info as never);}});
  expect(told.length).toBe(3);
  for(const[at,info]of told.entries()){
   expect(Object.keys(info.phases!).sort()).toEqual([...(at===0?["plan.facts","plan.index","plan.settle"]:[]),"compute","compute.projects","compute.setup","compute.tail","fragments","plan","prime",...(at===2?["pack","patch","publish"]:[])].sort());
   for(const value of Object.values(info.phases!))expect(Number.isFinite(value)&&value>=0).toBe(true);
   expect([info.phases!["compute.setup"],info.phases!["compute.projects"],info.phases!["compute.tail"]]).toEqual([7,11,3]);
  }
 }finally{rmSync(dir,{recursive:true,force:true});}
});

test("the shaped compute result forwards what the part said about inference and its stages, and nothing else",()=>{
 const part={owners:[],edgeOnly:[],edges:[],rows:[],env:{digest:"x",parts:{owners:[],packages:[],modules:[],workspaces:[],lock:null,taxonomy:"x"},rows:[]},externalNodes:{},parseUnavailable:[]};
 const shape=(extra:object)=>shapeComputeResultV1({workspaceRoot:"/w",part:{...part,...extra} as never,stubs:{}});
 expect(shape({inferred:3,phases:{tail:5}})).toMatchObject({inferred:3,phases:{tail:5}});
 const bare=shape({});expect("inferred" in bare).toBe(false);expect("phases" in bare).toBe(false);
 expect("inferred" in (shape({inferred:"3"}) as object)).toBe(false);
});
