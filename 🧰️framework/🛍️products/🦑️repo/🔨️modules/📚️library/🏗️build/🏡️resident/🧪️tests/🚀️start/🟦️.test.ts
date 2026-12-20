import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import {posix} from "node:path";
import ts from "typescript";
import cases from "./🔣️.json" with {type:"json"};
function actual(name:string,url:URL,ports:Record<string,unknown>){const text=readFileSync(url,"utf8"),source=ts.createSourceFile("owner.ts",text,ts.ScriptTarget.ESNext,true),node=source.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text===name);if(!node)throw Error("Actual host owner required: "+name);const body=ts.transpileModule(node.getText(source).replace(/^export /u,"")+";return "+name+";",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;return new Function(...Object.keys(ports),body)(...Object.values(ports));}
const abandonVerdictV1=actual("abandonVerdictV1",new URL("../../🛡️drain/🟦️.ts",import.meta.url),{});

test("explicit start requests its exact generation and prints only its matching status",async()=>{
 const validator=new Ajv({strict:true}).compile({type:"object",additionalProperties:false,required:["fault","success"],properties:{fault:{enum:["none","missing","implementation","root","state","tag","endpoint","pid","workspaces","rss","id","instance","kind","identityImplementation","unsafePid","fractionalPid"]},success:{type:"boolean"}}}),db=new Database(":memory:"),implementation="a".repeat(64),runtime={identity:{implementation,root:"/work",state:"/state"},tag:"abc",endpoint:"/endpoint"};
 class Unavailable extends Error{notice(){return "unavailable";}}
 const runHostCommandV1=actual("runHostCommandV1",new URL("../../⌨️command/🌐️host/🟨️.mjs",import.meta.url),{liveServicesV1:()=>[],probeConsentV1:()=>{},connectHostV1:()=>{},requestHostStatusV1:()=>{},spawnHostServiceV1:()=>{},HOST_POLICY_V1:{statusReplyMilliseconds:100},renderTextV1:(key:string,fields:unknown)=>({en:key+JSON.stringify(fields)}),HostUnavailableErrorV1:Unavailable,hostEndpointsV1:()=>runtime,process,performance});
 try{for(const row of cases){expect(validator(row)).toBe(true);let status:any={t:"service-status",id:1,instance:"fixture",pid:7,implementation,identity:{...runtime.identity,tag:runtime.tag,endpoint:runtime.endpoint},workspaces:[],rssMb:10};if(row.fault==="missing")status=undefined;else if(row.fault==="implementation")status.implementation="other";else if(row.fault==="root"||row.fault==="state"||row.fault==="tag"||row.fault==="endpoint")status.identity[row.fault]="other";else if(row.fault==="pid")status.pid=0;else if(row.fault==="workspaces")status.workspaces=null;else if(row.fault==="rss")status.rssMb=NaN;else if(row.fault==="id")status.id=2;else if(row.fault==="instance")status.instance="";else if(row.fault==="kind")status.t="welcome";else if(row.fault==="identityImplementation")status.identity.implementation="other";else if(row.fault==="unsafePid")status.pid=2**53;else if(row.fault==="fractionalPid")status.pid=1.5;
  const out:string[]=[],err:string[]=[];let destroyed=false,confirmed=false;
  const code=await runHostCommandV1({args:["start"],languages:["en"],implementation,command:[],cwd:"/work",runForeground:async()=>0,environment:{},probe:async()=>({state:"ready"} as never),requestStatus:async()=>status,spawn:(()=>()=>undefined) as never,connect:(async(options:Readonly<{fallback:boolean;root:string;confirm?:(value:unknown)=>Promise<void>}>)=>{expect(options.fallback).toBe(false);expect(options.root).toBe("/work");await options.confirm!({implementation,runtime,started:true} as never);confirmed=true;return{socket:{destroy:()=>{destroyed=true;}} as never,runtime,started:true} as never;}) as never,stdout:{write:(text:string)=>out.push(text)},stderr:{write:(text:string)=>err.push(text)}});
  const oracle=db.query("select ?='none' accepted").get(row.fault) as {accepted:number};expect(code===0,row.fault).toBe(row.success);expect(code===0,row.fault).toBe(Boolean(oracle.accepted));expect(confirmed).toBe(row.success);expect(destroyed).toBe(row.success);expect(out.length>0).toBe(row.success);expect(err.length>0).toBe(!row.success);
 }}finally{db.close();}
});

test("a refused readiness confirmation abandons only the owned unshared startup",async()=>{
 const text=readFileSync(new URL("../../🚪️client/🛰️plan/🟨️.mjs",import.meta.url),"utf8"),source=ts.createSourceFile("client.mjs",text,ts.ScriptTarget.ESNext,true,ts.ScriptKind.JS),node=source.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="connectHostV1");if(!node)throw Error("Actual host connection owner required");
 const body=ts.transpileModule(node.getText(source).replace(/^export /u,"")+";return connectHostV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{for(const mine of [false,true])for(const others of [0,1,null]){let sockets=0,abandoned=0,closed=0,destroyed=0;const socket={destroy:()=>{destroyed++;}},handle={alive:()=>true,abandon:async()=>{abandoned++;}},runtime={directory:"/fixture",tag:"t",lock:"l",log:"g",descriptor:"d",identity:{root:"/work"}},ports={HOST_POLICY_V1:{},hostEndpointsV1:()=>runtime,renderTextV1:()=>({en:""}),tryConnect:async()=>++sockets<3?undefined:socket,HostUnavailableErrorV1:Error,preparePrivateDirectoryV1:()=>{},performance,logSize:()=>0,createStartProgressV1:()=>()=>false,tryStartupOwnerV1:async()=>({verify:()=>{},close:()=>{closed++;}}),startingServiceV1:()=>mine?undefined:handle,othersAttachedV1:()=>others,abandonVerdictV1,probeServiceV1:()=>{},liveServicesV1:()=>[],createCpuProgressV1:()=>()=>false,STALL_LOAD_POLICY_V1:{},readTreeCpuMillisecondsV1:async()=>null,stallLimitMillisecondsV1:(base:number)=>base,startLoadPerCoreV1:()=>0,waitSchema:{definitions:{Policy:{const:{identifyMilliseconds:0,fallbackMilliseconds:0}}}},waitMessagesV1:()=>({en:""})};const run=new Function(...Object.keys(ports),body)(...Object.values(ports));await expect(run({implementation:"x",fallback:false,spawnService:async()=>handle,confirm:async()=>{throw Error("unverified");}})).rejects.toThrow("unverified");const oracle=db.query("select ?=1 and ?=0 abandon").get(mine?1:0,others) as {abandon:number};expect(abandoned).toBe(Number(oracle.abandon===1));expect(closed).toBe(1);expect(destroyed).toBe(1);}}
 finally{db.close();}
});

test("native warm consent cases remain a subset of the existing unprotected probe",()=>{
 const route=JSON.parse(readFileSync(new URL("./warm-route.json",import.meta.url),"utf8"));
 const owner=actual("protectedFolderOfV1",new URL("../../🔐️consent/🟨️.mjs",import.meta.url),{...posix,PROTECTED_FOLDERS_V1:["Downloads","Desktop","Documents"]});
 const db=new Database(":memory:");
 try{for(const row of route.consent){
  const found=owner(row.root,{platform:"darwin",home:row.home})!==undefined;
  const independent=db.query("select (? like ? || '/Documents/%' or ? like ? || '/Desktop/%' or ? like ? || '/Downloads/%') and ? <> '' as protected").get(posix.normalize(row.root),row.home,posix.normalize(row.root),row.home,posix.normalize(row.root),row.home,row.home) as {protected:number};
  expect(found,row.root).toBe(row.protected);
  if(row.native)expect(found,row.root).toBe(false);
  if(!row.root.includes("/documents/"))expect(Boolean(independent.protected),row.root).toBe(row.protected);
 }}finally{db.close();}
});
