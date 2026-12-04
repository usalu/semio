import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {beginSealedDependencySetupV1} from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/⚙️setup/🟦️.ts";
import {setupDependencyStoreSealedV1,type SealedDependencySetupPortsV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const here=import.meta.dir,python=testPythonV1();
type Case=(typeof fixture.cases)[number];
async function run(row:Case){
 const events:string[]=[],sealed:string[]=[];
 const fail=<T>(value:T)=>()=>{if(row.evidenceFails)throw Error("unreadable");return value;};
 let reads=0;
 const ports:SealedDependencySetupPortsV1={
  evidence:{envelope:fail(row.envelope),pending:fail(row.pending),funding:fail(row.funding)},
  stamp:{
   key:()=>{if(!row.keyAvailable)return undefined;reads++;return row.sourceMovedDuring&&reads>1?{key:"after",source:"moved"}:{key:reads>1?"after":"before",source:"same"};},
   sealed:()=>row.sealedMatches?"before":"other",seal:(_root,key)=>{sealed.push(key);},bypassed:row.bypassed
  },
  fund:async()=>{events.push("fund");},say:()=>{events.push("say");}
 };
 await setupDependencyStoreSealedV1({} as never,{signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>{},yieldContinuation:async()=>{}} as never,"/root",ports);
 return {funded:events.includes("fund"),said:events.includes("say"),sealed:sealed.length>0,sealedKey:sealed[0]};
}

test("an unchanged funded store takes no funding and a changed one is funded and sealed, as the language-agnostic table says",async()=>{
 for(const row of fixture.cases){
  const got=await run(row);
  expect({funded:got.funded,said:got.said,sealed:got.sealed},row.name).toEqual(row.expect);
  if(got.sealed)expect(got.sealedKey,row.name).toBe("after");
 }
});

test("the independent Python decision table agrees with every case",()=>{
 if(python===null)throw new Error("A Python 3 interpreter is required for the independent implementation");
 const out=spawnSync(python,["-I",join(here,"🐍️.py")],{input:JSON.stringify(fixture),encoding:"utf8"});
 if(out.status!==0)throw new Error(out.stderr);
 expect(JSON.parse(out.stdout)).toEqual(fixture.cases.map(row=>row.expect));
});

test("beginSealedDependencySetupV1 never seals a key it could not derive and never reads the image when the stamp is bypassed",async()=>{
 let touched=false;
 const evidence={envelope:()=>{touched=true;return true;},pending:()=>false,funding:()=>true};
 const stamp={key:()=>undefined,sealed:()=>undefined,seal:()=>{throw Error("sealed");},bypassed:false};
 const first=await beginSealedDependencySetupV1("/root",evidence,stamp);
 await first.seal();
 expect([first.current,touched]).toEqual([false,false]);
 const second=await beginSealedDependencySetupV1("/root",evidence,{...stamp,key:()=>({key:"k",source:"s"}),bypassed:true});
 expect([second.current,touched]).toEqual([false,false]);
});

test("a sibling that sealed the store while this run waited for the image is noticed once the image is held, so it is not funded again",async()=>{
 let sealedReads=0;const asked:boolean[]=[];
 const ports:SealedDependencySetupPortsV1={
  evidence:{envelope:()=>true,pending:()=>false,funding:()=>true},
  stamp:{key:()=>({key:"k",source:"s"}),sealed:()=>++sealedReads===1?"other":"k",seal:()=>{},bypassed:false},
  fund:async revalidate=>{asked.push(await revalidate());},say:()=>{}
 };
 await setupDependencyStoreSealedV1({} as never,{signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>{},yieldContinuation:async()=>{}} as never,"/root",ports);
 expect(asked).toEqual([true]);
});
