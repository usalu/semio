import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {mkdtempSync,rmSync} from "node:fs";
import {join} from "node:path";
import cases from "./scheduler.json";
import {SemioStoreV1} from "../../../🗄️store/🟦️.ts";
import {runSemioTasksV1} from "../../🟦️.ts";
import {readBuildGraphV1} from "../../../../../🕸️graph/🟦️.ts";
test("the scheduler forwards producer outcomes only to successful dependents",async()=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Ticket artifacts required");const validate=new Ajv({strict:false}).compile({type:"array",items:{type:"object",required:["producerExit","expectedSite","expectedProof"]}});expect(validate(cases)).toBe(true);
 const db=new Database(":memory:"),oracle=db.query("select ?1=0 as site, ?1=0 as proof");
 try{for(const row of cases){const root=mkdtempSync(join(output,"so-")),marker=Object.freeze({}),graph=readBuildGraphV1({version:1,projects:{fixture:{name:"fixture",root:".",targets:{flow:{execution:{kind:"command",program:"noop"},cache:false,outputs:[]},site:{execution:{kind:"command",program:"noop"},cache:false,outputs:[],dependsOn:["fixture:flow"]}}}},dependencies:[]});let site=false,received:unknown;
 try{await runSemioTasksV1(graph,{tasks:["fixture:site"],args:[],parallel:1},{workspace:root,store:new SemioStoreV1(join(root,"store")),inventory:async()=>[],execute:async(task,_signal,_write,_started,dependencies)=>{if(task.target==="flow")return {exitCode:row.producerExit,flowGeneration:marker as any};site=true;received=dependencies?.[0]?.outcome;return {exitCode:0}},environment:{},now:Date.now,write:()=>{}},{signal:new AbortController().signal});const expected=oracle.get(row.producerExit) as {site:number;proof:number};expect(site).toBe(Boolean(expected.site));expect(received===marker).toBe(Boolean(expected.proof));expect(site).toBe(row.expectedSite);expect(received===marker).toBe(row.expectedProof);}finally{rmSync(root,{recursive:true,force:true})}
 }}finally{db.close()}
});

test("restored producer outputs never invent a live generation outcome",async()=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Ticket artifacts required");const root=mkdtempSync(join(output,"sr-")),marker=Object.freeze({}),graph=readBuildGraphV1({version:1,projects:{fixture:{name:"fixture",root:".",targets:{flow:{execution:{kind:"command",program:"noop"},cache:true,inputs:[],outputs:[]},site:{execution:{kind:"command",program:"noop"},cache:false,outputs:[],dependsOn:["fixture:flow"]}}}},dependencies:[]}),store=new SemioStoreV1(join(root,"store"));let calls=0;const observed:unknown[]=[];
 try{const ports={workspace:root,store,inventory:async()=>[],actionKey:async()=>"a".repeat(64),execute:async(task:any,_signal:any,_write:any,_started:any,dependencies:any)=>{if(task.target==="flow"){calls++;return {exitCode:0,flowGeneration:marker as any}}observed.push(dependencies?.[0]?.outcome);return {exitCode:0}},environment:{},now:Date.now,write:()=>{}};for(let i=0;i<2;i++)await runSemioTasksV1(graph,{tasks:["fixture:site"],args:[],parallel:1},ports,{signal:new AbortController().signal});expect(calls).toBe(1);expect(observed).toEqual([marker,undefined]);}finally{rmSync(root,{recursive:true,force:true})}
});
