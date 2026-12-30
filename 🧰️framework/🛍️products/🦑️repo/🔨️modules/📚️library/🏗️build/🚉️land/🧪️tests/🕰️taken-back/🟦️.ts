/** 🕰️ Law: a landing refuses, before its expensive gates, a stage that brings back lines an earlier landing removed while it lacks lines that landing added; a stage that only changes added lines is noted; `takesBack` in stage.json with a reason lets one path through. A language-agnostic table, an independent Python reading and real records in a scratch tree.
 * @see ../../🕰️taken-back/🟦️.ts @see ../../🧭️flow/🟦️.ts */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {landArgumentsV1,landCheckoutV1,landRecordRollbackV1,validateLandDocumentV1,type LandChangesetV1,type LandPolicyV1} from "../../🟦️.ts";
import {landRunV1} from "../../🧭️flow/🟦️.ts";
import {landBatchV1} from "../../🧺️batch/🟦️.ts";
import landPolicy from "../../🔣️.json" with {type:"json"};
import {landGeneratedPathsV1,landTakenBackGateV1,landTakenBackV1} from "../../🕰️taken-back/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "./🧬️.json" with {type:"json"};

const write=(folder:string,files:Readonly<Record<string,string>>)=>{for(const [path,text] of Object.entries(files)){mkdirSync(dirname(join(folder,path)),{recursive:true});writeFileSync(join(folder,path),text);}};
const scratch=(run:(folder:string)=>Promise<void>)=>async()=>{const folder=mkdtempSync(join(tmpdir(),"semio-taken-back-"));try{await run(folder);}finally{rmSync(folder,{recursive:true,force:true});}};
const paths=()=>fixture.cases.map(row=>({path:row.name,staged:row.staged,live:row.live,records:row.records}));

test("the table follows its schema and the rule equals the table and the independent oracle",()=>{
 expect(new Ajv({strict:false}).validate(schema,fixture)).toBe(true);
 const found=landTakenBackV1(paths(),fixture.leastCharacters);
 for(const row of fixture.cases)expect<string[]>(found.filter(finding=>finding.path===row.name).map(finding=>finding.kind),row.name).toEqual(row.expect);
 const oracle=spawnSync(testPythonV1()!,["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify({leastCharacters:fixture.leastCharacters,paths:paths()}),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 expect(found.map(row=>[row.path,row.landing,row.kind,row.back,row.missing])).toEqual((JSON.parse(oracle.stdout) as typeof found).map(row=>[row.path,row.landing,row.kind,row.back,row.missing]));
});

test("the generated files are exactly the ones the contracts and the policy name, as the independent oracle reads them",()=>{
 const wanted=landGeneratedPathsV1(fixture.generated.paths,fixture.generated.contracts,fixture.generated.also);
 expect([...wanted]).toEqual(fixture.generated.expect);
 const oracle=spawnSync(testPythonV1()!,["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify({generated:fixture.generated}),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual(fixture.generated.expect);
});

test("the policy takes the generated files from the list of the repository, which names no hand-written source of the landing",()=>{
 let checkout=import.meta.dir;while(!checkout.endsWith("🧰️framework"))checkout=join(checkout,"..");checkout=join(checkout,"..");
 const rule=landPolicy.takenBack.generated,contracts=(JSON.parse(readFileSync(join(checkout,rule.contracts),"utf8")) as Record<string,typeof fixture.generated.contracts>)[rule.member]!;
 const probe=["Cargo.lock","bun.lock","🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/🗜️runtime/🔣️.json",rule.contracts,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/🔣️catalog.json","🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts"];
 expect([...landGeneratedPathsV1(probe,contracts,rule.also)]).toEqual(probe.slice(0,3));
});

test("a generated file is not compared and is counted in one line; a hand-written file with the same text is refused",scratch(async folder=>{
 for(const [path,refused] of [["Cargo.lock",false],["lib/a.ts",true]] as const){
  const at=join(folder,refused?"hand":"generated"),root=join(at,"live"),rule=landPolicy.takenBack.generated,notices:string[]=[];
  write(root,{[path]:OLD,[rule.contracts]:JSON.stringify({[rule.member]:fixture.generated.contracts})});
  const change=(staged:string)=>({stage:{version:1 as const,id:"late",lane:"T1",title:"late",bases:{},deletes:[]},entries:[{path,op:"write" as const,base:null,after:"1".repeat(64),area:"none"}],bytes:new Map([[path,Buffer.from(staged)]])});
  landRecordRollbackV1(root,{...change(NEW),stage:{...change(NEW).stage,id:"guard-stage"}},join(at,"cache"),Date.now()-60_000);
  write(root,{[path]:NEW});
  const answer=await landTakenBackGateV1({root,changeset:change(OLD),cacheDirectory:join(at,"cache"),now:Date.now(),language:"en",notice:line=>notices.push(line)});
  expect(answer.length>0,path).toBe(refused);
  expect(notices.filter(line=>line.includes("generated file")),path).toEqual(refused?[]:["1 generated file(s) not compared with earlier landings: "+path]);
 }
}));

const OLD="export const timeoutSeconds = 30;\n",NEW="export const timeoutSeconds = 90;\nexport const refusesLiveWrites = true;\n",NOW=1_800_000_000_000;
const changeset=(staged:string,takesBack?:readonly {path:string;reason:string}[]):LandChangesetV1=>({stage:{version:1,id:"late",lane:"T1",title:"late",bases:{},deletes:[],...takesBack?{takesBack}:{}},entries:[{path:"lib/a.ts",op:"write",base:null,after:"1".repeat(64),area:"none"}],bytes:new Map([["lib/a.ts",Buffer.from(staged)]])});
const gate=async(folder:string,staged:string,language:"en"|"de",takesBack?:readonly {path:string;reason:string}[],now=Date.now())=>{const notices:string[]=[],refused=await landTakenBackGateV1({root:join(folder,"live"),changeset:changeset(staged,takesBack),stages:join(folder,"stages"),cacheDirectory:join(folder,"cache"),now,language,notice:line=>notices.push(line)});return {refused:refused.join("\n"),notices:notices.join("\n")};};
/** A live tree on which `guard-stage` landed, recorded as a rollback point of `repo land` or as a hand landing beside the stages. */
const landedTree=(folder:string,record:"point"|"hand")=>{
 write(join(folder,"live"),{"lib/a.ts":OLD});mkdirSync(join(folder,"stages"),{recursive:true});
 if(record==="point")landRecordRollbackV1(join(folder,"live"),{...changeset(NEW),stage:{version:1,id:"guard-stage",lane:"T1",title:"guard",bases:{},deletes:[]}},join(folder,"cache"),Date.now()-60_000);
 else write(join(folder,"stages"),{"guard-stage/stage.json":JSON.stringify({version:1,id:"guard-stage",lane:"T1",title:"guard",bases:{"lib/a.ts":"0".repeat(64)},deletes:[]}),"guard-stage/tree/lib/a.ts":NEW,"guard-stage-rollback-2026-12-27/lib/a.ts":OLD});
 write(join(folder,"live"),{"lib/a.ts":NEW});
};

for(const record of ["point","hand"] as const)test("a stage that takes back a landing recorded as a "+record+" is refused with path, landing and lines in both languages; a reason in stage.json lets it through",scratch(async folder=>{
 landedTree(folder,record);
 for(const [language,words] of [["en","takes back what"],["de","nimmt zurück, was"]] as const){
  const {refused}=await gate(folder,OLD,language);
  for(const part of [words,"lib/a.ts","guard-stage","timeoutSeconds = 30","refusesLiveWrites"])expect(refused).toContain(part);
 }
 const declared=await gate(folder,OLD,"en",[{path:"lib/a.ts",reason:"the guard was wrong"}]);
 expect(declared.refused).toBe("");expect(declared.notices).toContain("the guard was wrong");
 expect((await gate(folder,NEW,"en")).refused).toBe("");
 expect((await gate(folder,OLD,"en",undefined,NOW+40*86_400_000)).refused,"a landing older than the window is not judged").toBe("");
}));

test("a landing that was rolled back and its rollback do not count",scratch(async folder=>{
 landedTree(folder,"point");
 const landing=(await import("node:fs")).readdirSync(join(folder,"cache","rollback"))[0]!;
 landRecordRollbackV1(join(folder,"live"),{...changeset(OLD),stage:{version:1,id:"rollback-"+landing.slice(0,50),lane:"T1",title:"Rollback",bases:{},deletes:[]}},join(folder,"cache"),Date.now());
 write(join(folder,"live"),{"lib/a.ts":OLD});
 expect((await gate(folder,NEW,"en")).refused).toBe("");
}));

test("stage.json takes back only per path and with a reason",()=>{
 const stage={version:1,id:"x",lane:"T1",title:"x",bases:{},deletes:[]};
 expect(validateLandDocumentV1("Stage",{...stage,takesBack:[{path:"lib/a.ts",reason:"why"}]})).toEqual([]);
 for(const takesBack of [true,["lib/a.ts"],[{path:"lib/a.ts"}],[{path:"lib/a.ts",reason:""}]])expect(validateLandDocumentV1("Stage",{...stage,takesBack}).length,JSON.stringify(takesBack)).toBeGreaterThan(0);
});

test("a landing refuses a taken-back stage before it builds an overlay or runs a gate, and goes on when stage.json says why",scratch(async folder=>{
 for(const [reason,status] of [[undefined,"refused"],["the guard was wrong","checked"]] as const){
  const root=join(folder,"flow-"+status,"live"),stage=join(folder,"flow-"+status,"stages","late"),cache=join(folder,"cache-"+status),said:string[]=[];
  write(root,{"tsconfig.json":"{}","package.json":"{}","landings.md":"# landings\n","lib/a.ts":OLD});mkdirSync(join(root,"locks"),{recursive:true});
  landRecordRollbackV1(root,{...changeset(NEW),stage:{version:1,id:"guard-stage",lane:"T1",title:"guard",bases:{},deletes:[]}},cache,Date.now()-60_000);
  write(root,{"lib/a.ts":NEW});
  const limits={...landPolicy,areas:[{prefix:"lib",area:"derive",cadence:"closure"}],locks:{...landPolicy.locks,root:"locks",waitMilliseconds:50,pollMilliseconds:1},landings:{...landPolicy.landings,file:"../landings.md"},overlay:{...landPolicy.overlay,roots:["lib"],rustRoots:[],rootFiles:["tsconfig.json","package.json"],links:[],inputs:[],mirrors:{}},gates:{...landPolicy.gates,affected:false}} as unknown as LandPolicyV1;
  landCheckoutV1(root,stage,["lib/a.ts"],{lane:"T1",title:"Late stage"},root,limits);write(join(stage,"tree"),{"lib/a.ts":OLD});
  if(reason!==undefined){const file=join(stage,"stage.json");writeFileSync(file,JSON.stringify({...JSON.parse(readFileSync(file,"utf8")),takesBack:[{path:"lib/a.ts",reason}]}));}
  let ran=0;
  const result=await landRunV1(root,{mode:"check",directory:stage,id:undefined,options:{...landArgumentsV1(["x"]),lane:"T1",title:"Late stage",wave:"Wave T",outage:true},language:"en",environment:{}},{running:async()=>[],bench:async()=>({passed:true,lines:[]}),typecheck:async()=>{ran++;return {passed:true,lines:[]};},tests:async()=>({passed:true,lines:[]}),cacheDirectory:cache,notice:line=>{said.push(line);}},limits);
  expect(result.status,String(result.reason)).toBe(status);
  if(status==="refused"){expect(result.reason).toContain("guard-stage");expect([ran,said.filter(line=>line.includes("overlay"))]).toEqual([0,[]]);}
  else expect(said.join("\n")).toContain(reason!);
 }
}),60_000);

test("a batch leaves out only the member that takes a hand landing back, naming the landing, and lands it once its stage.json says why",scratch(async folder=>{
 for(const reason of [undefined,"the guard was wrong"]){
  const at=join(folder,reason===undefined?"refused":"declared"),root=join(at,"live"),stages=join(at,"stages"),late=join(stages,"late"),other=join(stages,"other");
  write(root,{"tsconfig.json":"{}","package.json":"{}","landings.md":"# landings\n","lib/a.ts":OLD,"lib/b.ts":"export const unrelated = 1;\n"});mkdirSync(join(root,"locks"),{recursive:true});
  write(stages,{"guard-stage/stage.json":JSON.stringify({version:1,id:"guard-stage",lane:"T1",title:"guard",bases:{"lib/a.ts":"0".repeat(64)},deletes:[]}),"guard-stage/tree/lib/a.ts":NEW,"guard-stage-rollback-2026-12-27/lib/a.ts":OLD});
  write(root,{"lib/a.ts":NEW});
  const limits={...landPolicy,areas:[{prefix:"lib",area:"derive",cadence:"closure"}],locks:{...landPolicy.locks,root:"locks",waitMilliseconds:50,pollMilliseconds:1},landings:{...landPolicy.landings,file:"../landings.md"},overlay:{...landPolicy.overlay,roots:["lib"],rustRoots:[],rootFiles:["tsconfig.json","package.json"],links:[],inputs:[],mirrors:{}},gates:{...landPolicy.gates,affected:false}} as unknown as LandPolicyV1;
  for(const [directory,path,text] of [[late,"lib/a.ts",OLD],[other,"lib/b.ts","export const unrelated = 2;\n"]] as const){landCheckoutV1(root,directory,[path],{lane:"T1",title:"Batch member"},root,limits);write(join(directory,"tree"),{[path]:text});}
  if(reason!==undefined){const file=join(late,"stage.json");writeFileSync(file,JSON.stringify({...JSON.parse(readFileSync(file,"utf8")),takesBack:[{path:"lib/a.ts",reason}]}));}
  const result=await landBatchV1(root,{directories:[late,other],template:{options:{...landArgumentsV1(["x"]),lane:"T1",wave:"Wave T",outage:true},language:"en",environment:{}}},{running:async()=>[],bench:async()=>({passed:true,lines:[]}),typecheck:async()=>({passed:true,lines:[]}),tests:async()=>({passed:true,lines:[]}),cacheDirectory:join(at,"cache"),notice:()=>{}},limits);
  expect([...result.landed].sort(),String(result.reason)).toEqual(reason===undefined?["other"]:["late","other"]);
  if(reason===undefined)expect(result.left.map(row=>[row.id,row.detail?.includes("guard-stage")])).toEqual([["late",true]]);
 }
}),60_000);
