/** 🧾️ Contract: the accounting a farm call writes when it closes equals what the independent Python model in `./🐍️.py` derives from the same pool reports, and a real farm whose child ran a job says its line with no switch set.
 * @see ../../🟨️.mjs `farmAccountingV1` */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {EventEmitter} from "node:events";
import {mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import {requireTestToolV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {FARM_ACCOUNTING_MARKER_V1,closeProjectFarmsV1,farmAccountingV1,openProjectFarmV1 as openFarmV1} from "../../🟨️.mjs";
import {inferenceRecordIdentityV1} from "../../../../../../👁️observation/🟨️.mjs";
import {graphFarmIdentityV1} from "../../🪆️captured/🟨️.mjs";
import {farmGrantEnvironmentV1} from "../🧫️fixtures/🎟️grant/🟨️.mjs";
import fixture from "./🔣️.json";
import schema from "./🧬️schema/🔣️.json";

const python=requireTestToolV1("python"),oracle=join(import.meta.dir,"🐍️.py");
const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

class Answering extends EventEmitter{
 connected=true;exitCode:number|null=null;signalCode:string|null=null;
 constructor(){super();setImmediate(()=>this.emit("message",{type:"ready",pid:1,identity:graphFarmIdentityV1(inferenceRecordIdentityV1())}));}
 send(message:{type:string;id?:number}){
  if(message.type==="run")setImmediate(()=>this.emit("message",{type:"result",id:message.id,reply:{names:[],cpuMilliseconds:7,peakMegabytes:1,weight:0.01},rssMegabytes:50,footprintMegabytes:50}));
  else if(message.type==="shutdown"){this.exitCode=0;setImmediate(()=>this.emit("exit"));}
  return true;
 }
 kill(){this.exitCode=0;setImmediate(()=>this.emit("exit"));return true;}
}

test("the cases are well formed",()=>{
 const ajv=new Ajv({allErrors:true,strict:false});
 expect(ajv.validate(schema,fixture),JSON.stringify(ajv.errors)).toBe(true);
 expect(ajv.validate(schema,{cases:[]})).toBe(false);
 expect(ajv.validate(schema,{cases:[{...fixture.cases[0],pools:[{jobs:-1}]}]})).toBe(false);
});

test("the accounting of every case equals the model",()=>{
 const run=spawnSync(python,["-I",oracle],{input:JSON.stringify(fixture),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout);
 expect(fixture.cases.map(each=>farmAccountingV1(each.pools,each.cpuMilliseconds,each.projects))).toEqual(expected);
});

test("a farm call says its accounting when it closes, without the phases switch",async()=>{
 const root=realpathSync(mkdtempSync(join(realpathSync(tmpdir()),"farm-accounting-")));roots.push(root);
 const lines:string[]=[];
 const farm=openFarmV1({adopt:(()=>({published:1,present:0,declined:false})) as never,workspaceRoot:root,context:{registry:null},contracts:{},launch:null,projects:566,commandInputs:null,projectsByRoot:new Map(),componentRoots:[],environment:farmGrantEnvironmentV1(root,"farm_accounting_0001"),processed:()=>400,cores:10,immediate:true,write:line=>{lines.push(line);},
  spawnProcess:(()=>new Answering()) as never,
  request:(()=>({granted:Promise.resolve(undefined),release:()=>undefined})) as never})!;
 const job={name:"p",root:"p",json:{},native:false,pipeline:false,nativeRoot:"p",selectedInputs:[],head:[],cacheKey:"0".repeat(24)};
 await farm.prepare(job);
 await farm.close();await closeProjectFarmsV1();
 const said=lines.filter(line=>line.startsWith(FARM_ACCOUNTING_MARKER_V1));
 expect(said.length).toBe(1);
 const row=JSON.parse(said[0].slice(FARM_ACCOUNTING_MARKER_V1.length));
 expect(row).toMatchObject({projects:566,pools:1,jobs:1});
 expect(row.workedMilliseconds).toBeGreaterThanOrEqual(0);
 expect(lines.some(line=>line.startsWith("[graph-farm] "))).toBe(false);
});
