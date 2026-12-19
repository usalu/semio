/** 👁️ Contract: a snapshot lane is never removed while any live process reads from it, whoever holds its lease and however long the command runs; the retirement and a reader that registers meanwhile exclude each other, and the registration ends with its process.
 * @see ../🟦️.ts
 * @see ../../🪨️lane-store/🟦️.ts */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawn} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import policy from "../../🔣️.json" with {type:"json"};
import {snapshotPruneV1} from "../../🪨️lane-store/🟦️.ts";
import {snapshotPruneV1 as pruneLeaf} from "../../🧹️lanes/🟦️.ts";
import {snapshotLaneReaderEnterV1,snapshotLaneReadersV1,snapshotLaneRetireBeginV1} from "../🟦️.ts";
import vectors from "./vectors.json" with {type:"json"};
import schema from "./vectors.schema.json" with {type:"json"};

const here=dirname(fileURLToPath(import.meta.url)),module=join(here,"../🟦️.ts");
const scratch=(run:(base:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"semio-readers-")),base=join(directory,"s");mkdirSync(base);try{await run(base);}finally{rmSync(directory,{recursive:true,force:true});}};
const lane=(base:string,name:string,hours:number)=>{mkdirSync(join(base,name),{recursive:true});writeFileSync(join(base,name,"marker"),name);const file=join(base,name+".lane.json");writeFileSync(file,'{"generation":1}');const at=new Date(Date.now()-hours*3600_000);utimesSync(file,at,at);};
const reader=(base:string,name:string)=>new Promise<{stop:()=>Promise<void>}>((accept,reject)=>{
 const child=spawn(process.execPath,["-e",`const {snapshotLaneReaderEnterV1}=await import(${JSON.stringify(module)});if(!snapshotLaneReaderEnterV1(${JSON.stringify(base)},${JSON.stringify(name)}))process.exit(3);console.log("ready");setInterval(()=>{},1000);`],{stdio:["ignore","pipe","inherit"]});
 child.once("error",reject);
 child.stdout.once("data",()=>accept({stop:()=>new Promise<void>(done=>{if(child.exitCode!==null||child.signalCode!==null)return done();child.once("exit",()=>done());child.kill();})}));
 child.once("exit",code=>reject(Error("reader exited "+code)));
});

test("the vectors satisfy their schema, validated by Ajv",()=>{
 const validate=new Ajv({allErrors:true,strict:false}).compile(schema);
 expect(validate(vectors),JSON.stringify(validate.errors)).toBe(true);
});

for(const [name,prune] of [["lane store",snapshotPruneV1],["leaf",pruneLeaf]] as const)test(`pruning (${name}) leaves a lane a live reader holds, without any lease, until the reader ends`,scratch(async base=>{
 expect(policy.storage.maximumLanes).toBeGreaterThan(0);
 lane(base,vectors.lane,vectors.hours);
 const held=await reader(base,vectors.lane);
 try{
  for(const step of vectors.steps){
   if(step.reader==="ended"){await held.stop();for(let spin=0;spin<50&&snapshotLaneReadersV1(base,vectors.lane)>0;spin++)await new Promise(done=>setTimeout(done,20));}
   expect([...await prune(base,Date.now(),policy)]).toEqual(step.expectGone);
   expect(existsSync(join(base,vectors.lane,"marker"))).toBe(step.expectLane);
  }
 }finally{await held.stop().catch(()=>undefined);}
}));

test("a reader that registers while the lane is retiring is refused and a retirement that finds a reader gives the lane back",scratch(async base=>{
 lane(base,"a",20);
 const retiring=snapshotLaneRetireBeginV1(base,"a")!;
 expect(retiring).toBeDefined();
 expect(snapshotLaneReaderEnterV1(base,"a")).toBeUndefined();
 retiring.abort();
 const release=snapshotLaneReaderEnterV1(base,"a")!;
 expect(release).toBeDefined();
 expect(snapshotLaneRetireBeginV1(base,"a")).toBeUndefined();
 expect(snapshotLaneReadersV1(base,"a")).toBe(1);
 release();
 expect(snapshotLaneReadersV1(base,"a")).toBe(0);
 const again=snapshotLaneRetireBeginV1(base,"a")!;
 again.commit();
 expect(existsSync(join(base,policy.storage.readersDirectory,"a"))).toBe(false);
}));

test("a registration of an ended process is void and removed",scratch(async base=>{
 lane(base,"a",20);
 const dead=spawn(process.execPath,["-e",""]);await new Promise(done=>dead.once("exit",done));
 const directory=join(base,policy.storage.readersDirectory,"a");mkdirSync(directory,{recursive:true});
 const file=join(directory,dead.pid+"-ffff");writeFileSync(file,JSON.stringify({pid:dead.pid,startMs:1}));
 expect(snapshotLaneReadersV1(base,"a")).toBe(0);
 expect(existsSync(file)).toBe(false);
}));

test("concurrent readers and retirements never lose a lane that a registered reader holds",scratch(async base=>{
 for(let round=0;round<vectors.race.rounds;round++){
  const name="r"+round;lane(base,name,vectors.hours);
  const held=new Set<number>();let gone=false,violations=0;
  const readers=Array.from({length:vectors.race.readers},(_,index)=>(async()=>{
   await new Promise(done=>setTimeout(done,index%5));
   const release=snapshotLaneReaderEnterV1(base,name);
   if(release===undefined)return;
   held.add(index);
   await new Promise(done=>setTimeout(done,2));
   if(!existsSync(join(base,name,"marker")))violations++;
   held.delete(index);release();
  })());
  const retire=(async()=>{
   for(let attempt=0;attempt<40&&!gone;attempt++){
    const retiring=snapshotLaneRetireBeginV1(base,name);
    if(retiring!==undefined){
     if(held.size>0)violations++;
     rmSync(join(base,name),{recursive:true,force:true});retiring.commit();gone=true;
    }
    await new Promise(done=>setTimeout(done,1));
   }
  })();
  await Promise.all([...readers,retire]);
  expect(violations).toBe(0);
 }
}));
