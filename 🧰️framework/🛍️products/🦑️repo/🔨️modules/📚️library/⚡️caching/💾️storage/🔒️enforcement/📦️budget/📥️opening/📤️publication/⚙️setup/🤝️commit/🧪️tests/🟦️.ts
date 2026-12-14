import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {isRepoErrorV1} from "../../../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
import {sharedCommitDeltaV1,sharedPreparationExclusiveCommitV1,type SharedCommitPortsV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const here=import.meta.dir,python=testPythonV1();
type Case=(typeof fixture.cases)[number];
type Lock={clock:number;exclusive:boolean;sharedOk:number;sharedRefused:number;phases:string[];windows:number[]};

function world(row:Pick<Case,"initial"|"edits"|"prepareMilliseconds"|"commitMilliseconds">,readerEvery=0){
 const lock:Lock={clock:0,exclusive:false,sharedOk:0,sharedRefused:0,phases:[],windows:[]},current:Record<string,string>={...row.initial} as Record<string,string>,prepared:string[][]=[];
 let prepares=0;
 const reader=()=>{if(lock.exclusive)lock.sharedRefused++;else lock.sharedOk++;};
 const ports:SharedCommitPortsV1<string[]>={
  what:"the dependency store",
  fingerprint:()=>({...current}),
  prepare:async(keys,staged)=>{
   const edit=(row.edits[prepares++]??{})as Record<string,string|null>;
   const step=readerEvery||row.prepareMilliseconds;
   for(let spent=0;spent<row.prepareMilliseconds;spent+=step){lock.clock+=Math.min(step,row.prepareMilliseconds-spent);reader();}
   for(const[key,value]of Object.entries(edit)){if(value===null)delete current[key];else current[key]=value;}
   prepared.push([...keys]);return[...(staged??[]),...keys];
  },
  exclusive:async window=>{const opened=lock.clock;lock.exclusive=true;try{return await window();}finally{lock.exclusive=false;lock.windows.push(lock.clock-opened);}},
  commit:async()=>{lock.clock+=row.commitMilliseconds;},
  publish:phase=>{lock.phases.push(phase);},
  now:()=>lock.clock,
  check:()=>{}
 };
 return{ports,lock,prepared};
}

async function outcome(row:Case){
 const w=world(row);
 try{const done=await sharedPreparationExclusiveCommitV1(w.ports);return{outcome:"committed",rounds:done.rounds,restaged:done.restaged.map(keys=>[...keys]),exclusiveMilliseconds:done.exclusiveMilliseconds};}
 catch(error){
  const refused=isRepoErrorV1(error)?error.key:"";
  if(refused==="caching.shared-commit.window-exceeded")return{outcome:"window-exceeded",rounds:1,restaged:[],exclusiveMilliseconds:w.lock.windows.at(-1)!};
  if(refused==="caching.shared-commit.conflict")return{outcome:"conflict",rounds:w.lock.windows.length,restaged:w.prepared.slice(1).map(keys=>[...keys]),exclusiveMilliseconds:0};
  throw error;
 }
}

test("every case of the language-agnostic table behaves as specified",async()=>{
 for(const row of fixture.cases)expect(await outcome(row),row.name).toEqual(row.expect);
});

test("the independent Python model agrees with every case",()=>{
 if(python===null)throw new Error("A Python 3 interpreter is required for the independent implementation");
 const out=spawnSync(python,["-I",join(here,"🐍️.py")],{input:JSON.stringify(fixture),encoding:"utf8"});
 if(out.status!==0)throw new Error(out.stderr);
 expect(JSON.parse(out.stdout)).toEqual(fixture.cases.map(row=>row.expect));
});

test("a ten minute preparation lets every shared reader proceed and keeps the exclusive window bounded",async()=>{
 const row={initial:{a:"1",b:"1"},edits:[],prepareMilliseconds:600000,commitMilliseconds:250};
 const w=world(row,1000),done=await sharedPreparationExclusiveCommitV1(w.ports);
 expect([w.lock.sharedOk,w.lock.sharedRefused]).toEqual([600,0]);
 expect(done.exclusiveMilliseconds).toBe(250);
 expect(w.lock.windows).toEqual([250]);
 expect(Math.max(...w.lock.windows)).toBeLessThanOrEqual(fixture.limits.maximumExclusiveMilliseconds);
 expect(w.lock.clock).toBe(600250);
 expect(w.lock.phases).toEqual(["preparing-shared","committing-exclusive"]);
});

test("a commit-time conflict closes the window at once, re-stages only the moved key under shared access and then commits",async()=>{
 const row={initial:{a:"1",b:"1",c:"1"},edits:[{b:"2"}],prepareMilliseconds:60000,commitMilliseconds:100};
 const w=world(row,1000),done=await sharedPreparationExclusiveCommitV1(w.ports);
 expect(w.prepared).toEqual([["a","b","c"],["b"]]);
 expect(done.rounds).toBe(2);
 expect(w.lock.windows).toEqual([0,100]);
 expect([w.lock.sharedOk,w.lock.sharedRefused]).toEqual([120,0]);
 expect(w.lock.phases).toEqual(["preparing-shared","committing-exclusive","restaging-shared","committing-exclusive"]);
});

test("the delta names every key that appeared, vanished or changed",()=>{
 expect(sharedCommitDeltaV1({a:"1",b:"1",c:"1"},{a:"1",b:"2",d:"1"})).toEqual(["b","c","d"]);
 expect(sharedCommitDeltaV1({a:"1"},{a:"1"})).toEqual([]);
});
