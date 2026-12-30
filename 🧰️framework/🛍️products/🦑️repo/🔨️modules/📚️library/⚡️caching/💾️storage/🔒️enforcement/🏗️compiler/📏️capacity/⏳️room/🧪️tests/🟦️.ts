/** ⏳️ Contract: a wait for room ends after its budget; for a build that repeats it ends as a typed momentary failure, which the repeat around it answers with every lock freed before the pause, and once that build waited its total for one image without getting room the end is final; room sets the total of that build and image back, waits at the same time count once, and an impossible requirement is refused at once. Equals an independent Python model. Doubles and an invented clock only.
 * @see ../🟦️.ts
 * @see ./🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {isArtifactCompilerTempfailV1,retryArtifactCompilerTempfailV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts";
import {createCompilerRoomBuildV1,waitForCompilerRoomV1,type CompilerRoomBuildV1,type RoomWaitPortsV1} from "../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import corpus from "./🔣️.json" with {type:"json"};

const python=testPythonV1()??"python3";
type RowV1=(typeof corpus.cases)[number];
function driven(row:RowV1){
 const events:string[]=[],free=[...row.free];let time=0,calls=0;
 const note=(event:string)=>{if(++calls>row.events.length+4)throw Error("called past the case");events.push(event);};
 const ports:RoomWaitPortsV1<string>={requiredBytes:row.requiredBytes,usableBytes:row.usableBytes,wait:row.wait,...row.repeats?{build:createCompilerRoomBuildV1()}:{},image:"x",totalMilliseconds:corpus.limitMilliseconds,callerLimit:row.callerLimit,budgetMilliseconds:corpus.budgetMilliseconds,now:()=>time,
  attempt:async()=>{note("attempt");const availableBytes=free.shift();if(availableBytes===undefined)throw Error("waited past the case");return availableBytes>=row.requiredBytes?{admitted:true,value:"admitted"}:{admitted:false,availableBytes};},
  relieve:async()=>{note("relieve");},poll:async()=>{note("poll");time+=corpus.pollMilliseconds;},
  refusal:async key=>key,momentary:facts=>{note("momentary "+facts.waitedMilliseconds);expect([facts.availableBytes,facts.requiredBytes]).toEqual([3,row.requiredBytes]);}};
 return{events,ports};
}

test("every case equals the independent Python model, and only the asked momentary end is one the repeat knows",async()=>{
 const run=spawnSync(python,["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8",timeout:20000});expect(run.status,run.stderr).toBe(0);
 const model=(JSON.parse(run.stdout) as {cases:{events:string[];result:string}[]}).cases;
 for(const [at,row] of corpus.cases.entries()){
  const{events,ports}=driven(row);
  const result=await waitForCompilerRoomV1(ports).catch((error:Error)=>{expect(isArtifactCompilerTempfailV1(error),row.name).toBe(error.message==="refused"&&events.some(event=>event.startsWith("momentary")));return isArtifactCompilerTempfailV1(error)?"momentary":error.message;});
  expect({events,result},row.name).toEqual({events:row.events,result:row.result});
  expect({events,result},row.name).toEqual(model[at]!);
 }
},60000);

test("a build that holds a lock goes on under its repeat and has let go before every pause, and a failure wrapped by the build is still known",async()=>{
 const asking=corpus.cases.find(row=>row.result==="momentary")!,admitted=corpus.cases.find(row=>row.name==="room after one poll")!;
 const seen:string[]=[];let held=false,runs=0;
 const build=async()=>{
  held=true;seen.push("held");
  try{return await waitForCompilerRoomV1(driven(++runs<3?asking:admitted).ports).catch(error=>{throw Object.assign(Error("component stage failed"),{cause:error});});}
  finally{held=false;seen.push("freed");}
 };
 const result=await retryArtifactCompilerTempfailV1(build,{check:()=>{if(runs>5)throw Error("repeated past the case");},report:()=>{},progress:()=>0,wait:async()=>{expect(held).toBe(false);seen.push("pause");}}).catch((error:Error)=>error.message);
 expect({result,runs,seen}).toEqual({result:"admitted",runs:3,seen:["held","freed","pause","held","freed","pause","held","freed"]});
});

type WaitV1=Readonly<{build:string;image:string;startMs:number;free:number[];repeats?:boolean;callerLimit?:boolean;cancel?:boolean}>;
async function sequence(waits:readonly WaitV1[]){
 const builds=new Map<string,CompilerRoomBuildV1>(),results:string[]=[],inAll:(number|null)[]=[];
 for(const row of waits){
  if(!builds.has(row.build))builds.set(row.build,createCompilerRoomBuildV1());
  const free=[...row.free],abort=new AbortController();let time=row.startMs,first:number|null|undefined;
  results.push(await waitForCompilerRoomV1<string>({requiredBytes:4,usableBytes:10,wait:true,...row.repeats===false?{}:{build:builds.get(row.build)!},image:row.image,totalMilliseconds:corpus.limitMilliseconds,callerLimit:row.callerLimit===true,budgetMilliseconds:corpus.budgetMilliseconds,now:()=>time,
   attempt:async()=>{const availableBytes=free.shift();if(availableBytes===undefined)throw Error("waited past the case");return availableBytes>=4?{admitted:true,value:"admitted"}:{admitted:false,availableBytes};},
   poll:async(_elapsed,_available,total)=>{if(first===undefined)first=total??null;if(row.cancel){abort.abort(Error("cancelled"));abort.signal.throwIfAborted();}time+=corpus.pollMilliseconds;},
   refusal:async key=>key,momentary:()=>{}}).catch((error:Error)=>isArtifactCompilerTempfailV1(error)?"momentary":error.message));
  inAll.push(first??null);
 }
 return{results,inAll};
}

test("every sequence of waits equals the independent Python model and the stated ends",async()=>{
 const run=spawnSync(python,["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8",timeout:20000});expect(run.status,run.stderr).toBe(0);
 const model=(JSON.parse(run.stdout) as {sequences:{results:string[];inAll:(number|null)[]}[]}).sequences;
 for(const [at,row] of corpus.sequences.entries()){
  const seen=await sequence(row.waits);
  expect(seen.results,row.name).toEqual(row.results);
  expect(seen,row.name).toEqual(model[at]!);
  if("inAll" in row)expect(seen.inAll,row.name).toEqual(row.inAll!);
 }
},60000);

test("the shipped total is four rounds, and the final line names in both languages what was waited, what is free and needed, the image and what helps in the order to do it",()=>{
 expect(schema.definitions.Wait.const.maximumTotalMilliseconds).toBe(7200000);
 expect(schema.definitions.Wait.const.maximumTotalMilliseconds).toBe(4*schema.definitions.Wait.const.maximumMilliseconds);
 for(const language of ["en","de"] as const){
  const text=schema.definitions.Wait.const.messages[language].exhausted;
  const order=["{total} s","{available}","{required}","{imageMaximum}","{units}","repo cache status --area=unit-cache,cargo-store","repo cache gc --area=unit-cache,cargo-store","--dry-run","SEMIO_COMPILER_CHILD_REBIRTH=waiting"].map(part=>text.indexOf(part));
  expect(order.every((at,index)=>at>(index?order[index-1]!:-1)),text).toBe(true);
  expect(schema.definitions.Wait.const.messages[language].inAll).toContain("{total} s");
 }
});

test("the momentary line says in both languages how long was waited in all",()=>{
 for(const language of ["en","de"] as const)expect(schema.definitions.Wait.const.messages[language].momentary).toContain("{waited} s");
});
