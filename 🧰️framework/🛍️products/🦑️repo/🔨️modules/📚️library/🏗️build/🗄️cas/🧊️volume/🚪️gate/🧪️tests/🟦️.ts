import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {casVolumeImageV1} from "../../🟦️.ts";
import {CAS_VOLUME_GATE_V1,casVolumeGateRefusalV1,createCasVolumeGateOfRootV1,createCasVolumeGateV1} from "../🟦️.ts";

type Step={at:number;mounted:boolean;op:"open"|"mark"|"applies";value?:boolean;expect?:boolean};
const path=join(import.meta.dir,"🔣️.json"),doc=JSON.parse(readFileSync(path,"utf8")) as {probeMilliseconds:number;cases:{name:string;applies:boolean;steps:Step[]}[]};
const run=spawnSync(testPythonV1()??"python3",["-I",join(import.meta.dir,"🐍️.py"),path],{encoding:"utf8"}),oracle=JSON.parse(run.stdout) as {answers:boolean[][]};

test("the independent oracle ran and answered every case",()=>{expect(run.status).toBe(0);expect(oracle.answers.length).toBe(doc.cases.length);});

test("the gate answers every fake mount state like the independent oracle and like the vector",()=>{
 expect(CAS_VOLUME_GATE_V1.probeMilliseconds).toBe(doc.probeMilliseconds);
 doc.cases.forEach((one,index)=>{
  let clock=0,mounted=false,applies=one.applies;
  const gate=createCasVolumeGateV1({applies:()=>applies,mounted:()=>mounted,now:()=>clock});
  const answers:boolean[]=[],expected:boolean[]=[];
  for(const step of one.steps){
   clock=step.at;mounted=step.mounted;
   if(step.op==="applies"){applies=step.value!;continue;}
   if(step.op==="mark"){gate.mark(step.value!);continue;}
   answers.push(gate.open());expected.push(step.expect!);
  }
  expect(answers,one.name).toEqual(expected);expect(answers,one.name).toEqual(oracle.answers[index]!);
 });
});

test("the refusal is a retryable 503 that names itself and says so in both languages",()=>{
 const refusal=casVolumeGateRefusalV1("/store/cas");
 expect(CAS_VOLUME_GATE_V1.retryAfterSeconds).toBeGreaterThanOrEqual(1);
 expect(refusal.retryAfterSeconds).toBe(CAS_VOLUME_GATE_V1.retryAfterSeconds);
 expect(refusal.text).toContain("/store/cas");expect(refusal.text).toContain(" / ");
 expect(refusal.text).toContain(CAS_VOLUME_GATE_V1.text.en.slice(0,20));expect(refusal.text).toContain(CAS_VOLUME_GATE_V1.text.de.slice(0,20));
});

test("the gate of a real root is closed for a plain directory next to an image, open without an image and on other platforms, and never creates the root",()=>{
 const base=mkdtempSync(join(tmpdir(),"cas-gate-")),root=join(base,"cas");
 try{
  expect(createCasVolumeGateOfRootV1(root,"darwin").open(),"no image: no volume is owed").toBe(true);
  mkdirSync(casVolumeImageV1(root),{recursive:true});writeFileSync(join(casVolumeImageV1(root),"Info.plist"),"x");
  expect(createCasVolumeGateOfRootV1(root,"darwin").open(),"an image and no root: not mounted").toBe(false);
  mkdirSync(root);expect(createCasVolumeGateOfRootV1(root,"darwin").open(),"an image and a plain root: not mounted").toBe(false);
  expect(createCasVolumeGateOfRootV1(root,"linux").open()).toBe(true);
 }finally{rmSync(base,{recursive:true,force:true});}
});
