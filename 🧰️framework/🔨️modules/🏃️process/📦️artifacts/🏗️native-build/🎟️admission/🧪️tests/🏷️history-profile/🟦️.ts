/** 🏷️ Contract: the learned forecast of a unit is keyed by the effective profile, including its link-time optimization. A lean (no LTO) final never inherits the peak a thin-LTO link of the same crate recorded, in the broker's history, in the seeds of the fleet sizing and in the local job reservation, and the cold forecast of a lean final fits the parent grant of a 16 GB host.
 * @see ../../🟦️.ts (`unitHistoryProfileV1`) */
import {join} from "node:path";
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {ADMISSION_POLICY_V1,admissionForecastHistoryV1,componentFinalCratePeaksV1,componentFinalPeaksV1,historyProfileLtoV1,predictPeakBytesV1,unitHistoryProfileV1,unitKeyLtoV1,unitKeyV1,type UnitObservationV1} from "../../🟦️.ts";
import {componentPassPeakMegabytesV1} from "../../../🧩️component-pass/🧵️job-slots/🟦️.ts";
import {passHistoryProfileV1} from "../../../🧩️component-pass/🟦️.ts";
import corpus from "./🔣️.json";
import corpusSchema from "./🧬️schema/🔣️.json";

const MB=1048576,policy=ADMISSION_POLICY_V1,row=(key:string,megabytes:number,atMs:number):UnitObservationV1=>({v:1,key,peakRssBytes:megabytes*MB,peakChargedBytes:megabytes*MB,pressured:false,outputBytes:1,wallMs:1,cpuMs:1,remainingMs:0,atMs,lines:10});
const history=()=>new Map(corpus.finals.history.map((item,atMs)=>[item.key,[row(item.key,item.megabytes,atMs)]] as const));

test("the corpus is closed by its schema",()=>{
 const ajv=new Ajv({strict:false});
 expect(ajv.validate(corpusSchema,corpus),JSON.stringify(ajv.errors)).toBe(true);
 expect(ajv.validate(corpusSchema,{...corpus,extra:1})).toBe(false);
});

test("thin LTO keeps the plain profile name and every other setting gets its own history profile",()=>{
 for(const item of corpus.profiles){
  expect(unitHistoryProfileV1(item.profile,item.lto)).toBe(item.key);
  expect(historyProfileLtoV1(item.key)??null).toBe(item.named);
  expect(unitKeyLtoV1(`pkg@crate|wasm32-wasip2|${item.key}|cdylib`)??null).toBe(item.named);
 }
});

test("a lean final has no exact history of its own and never reads the thin-LTO rows of the same crate",()=>{
 const thin=unitKeyV1({package:corpus.finals.package,crate:corpus.finals.crate,target:"wasm32-wasip2",crateTypes:["cdylib"]},"prototype"),lean=unitKeyV1({package:corpus.finals.package,crate:corpus.finals.crate,target:"wasm32-wasip2",crateTypes:["cdylib"]},unitHistoryProfileV1("prototype","off"));
 expect(thin).not.toBe(lean);
 const rows=history();
 expect(admissionForecastHistoryV1(thin,10,rows).map(item=>item.peakRssBytes/MB)).toEqual([corpus.finals.thinPeakMegabytes]);
 expect(admissionForecastHistoryV1(lean,10,rows).map(item=>item.peakRssBytes/MB)).toEqual([corpus.finals.leanPeakMegabytes]);
 expect(admissionForecastHistoryV1(lean,10,new Map([...rows].filter(([key])=>key===thin)))).toEqual([]);
 expect(componentFinalPeaksV1(rows,"prototype+lto-off")).toEqual([corpus.finals.leanPeakMegabytes*MB]);
 expect(componentFinalPeaksV1(rows,"prototype")).toEqual([corpus.finals.thinPeakMegabytes*MB]);
});

test("the seeds of the fleet sizing come only from rows of the profile the crate compiles with now",()=>{
 const rows=history(),crate=corpus.finals.crate;
 expect([...componentFinalCratePeaksV1(rows,()=> "prototype")]).toEqual([[crate,corpus.finals.thinPeakMegabytes]]);
 expect([...componentFinalCratePeaksV1(rows,()=> "prototype+lto-off")]).toEqual([[crate,corpus.finals.leanPeakMegabytes]]);
 expect(componentFinalCratePeaksV1(new Map([...rows].filter(([key])=>key.includes("|prototype|"))),()=> "prototype+lto-off").size).toBe(0);
 expect(componentFinalCratePeaksV1(rows,()=>undefined).size).toBe(0);
});

test("the cold forecast of a lean final fits the parent grant of a 16 GB host and the thin bound does not",()=>{
 expect(policy.componentLeanFinalBytes).toBe(corpus.cold.leanBytes);
 expect(policy.componentFinalBytes).toBe(corpus.cold.thinBytes);
 expect(predictPeakBytesV1([],{kloc:0,component:[],lean:true})).toBe(corpus.cold.leanBytes);
 expect(predictPeakBytesV1([],{kloc:0,component:[],lean:false})).toBe(corpus.cold.thinBytes);
 expect(corpus.cold.leanBytes/MB).toBeLessThanOrEqual(corpus.cold.parentGrantMegabytes);
 expect(corpus.cold.thinBytes/MB).toBeGreaterThan(corpus.cold.parentGrantMegabytes);
 expect(predictPeakBytesV1([corpus.finals.leanPeakMegabytes*MB],{kloc:0,component:[],lean:true})).toBe(Math.ceil(policy.headroom*corpus.finals.leanPeakMegabytes*MB));
});

test("the local reservation of a pass reads the history profile of the pass: the lean pass is not reserved at the thin peak",()=>{
 const rows=history(),pass=(profile:string)=>({profile,packages:[{name:corpus.finals.package}]});
 const thin=componentPassPeakMegabytesV1(rows,pass("prototype"),1),lean=componentPassPeakMegabytesV1(rows,pass("prototype+lto-off"),1);
 expect(thin).toBeGreaterThanOrEqual(corpus.finals.thinPeakMegabytes);
 expect(lean).toBeGreaterThanOrEqual(corpus.finals.leanPeakMegabytes);
 expect(lean).toBeLessThan(corpus.finals.thinPeakMegabytes);
 expect(componentPassPeakMegabytesV1(new Map(),pass("prototype+lto-off"),1)).toBe(corpus.cold.leanBytes/MB);
 expect(componentPassPeakMegabytesV1(new Map(),pass("prototype"),1)).toBe(corpus.cold.thinBytes/MB);
});

test("the history profile of a pass follows the profile policy: the lean compositions link without LTO, every other composition keeps the plain profile",()=>{
 const root="/repo",manifest=join(root,"🌎️hub","Cargo.toml"),pass=(...names:string[])=>({manifest,target:"wasm32-wasip2",profile:"prototype",packages:names.map(name=>({name,manifest}))});
 expect(passHistoryProfileV1(root,pass(corpus.finals.package))).toBe("prototype+lto-off");
 expect(passHistoryProfileV1(root,pass("semio-hub-other-component"))).toBe("prototype");
 expect(passHistoryProfileV1(root,pass(corpus.finals.package,"semio-hub-other-component"))).toBe("prototype");
 expect(()=>passHistoryProfileV1(root,{...pass(corpus.finals.package),profile:"dev"})).toThrow();
});

test("a workspace outside the profile owner registry keys its history as isolated instead of throwing, the composition alone decides the key",()=>{
 const root="/repo",stub=join(root,"stub-workspace","Cargo.toml"),hub=join(root,"🌎️hub","Cargo.toml"),pass=(manifest:string)=>({manifest,target:"wasm32-wasip2",profile:"prototype",packages:[{name:corpus.finals.package,manifest}]});
 const lean=corpus.profiles.find(item=>item.profile==="prototype"&&item.lto==="off")!.key;
 expect(passHistoryProfileV1(root,pass(stub))).toBe(lean);
 expect(passHistoryProfileV1(root,pass(hub))).toBe(lean);
 expect(passHistoryProfileV1(root,{...pass(stub),packages:[{name:"semio-hub-other-component",manifest:stub}]})).toBe("prototype");
 expect(()=>passHistoryProfileV1(root,{...pass(stub),profile:"dev"})).toThrow();
});
