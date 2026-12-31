/** 👶️ Stands for the preparing process: the real preparer host over a fake launch whose claims are real leases in a scratch directory. With `copies` it serves from the real shared model copies and dies by SIGKILL. */
import {appendFileSync,existsSync,readFileSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {serveMcpPreparerV1} from "../🏗️preparer/🟦️.ts";
import {readMcpModelHeadStampV1} from "../🤝️protocol/🟦️.ts";
import {createMcpPublicationProbeV1} from "../../🔭️publication/🟦️.ts";
import {createMcpModelCopyStoreV1,type McpModelCopiesV1} from "../../📦️component-models/🔗️copies/🟦️.ts";
import {createLeaseCustodyV1} from "../../../../../../../🔨️modules/🏃️process/🔒️leases/🧭️order/🟦️.ts";
import {acquireResourceLease,type ResourceLease} from "../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";

const setup=JSON.parse(process.env.MCP_FRONT_TEST!) as{directory:string;resource:string;command:string;args:string[];copy:boolean;watch?:string;die?:"before"|"during"|"after"|"always"|"lost";copies?:{root:string;source:string;files:string[]};stage?:"hang"|"hold";letGo?:boolean;heads?:string[];stale?:boolean;gate?:boolean};
const log=(event:string)=>appendFileSync(process.env.MCP_FRONT_TEST_LOG!,JSON.stringify({event,pid:process.pid})+"\n");
const first=!existsSync(join(setup.directory,"died")),dies=(at:string)=>setup.die==="always"&&at==="before"||setup.die==="lost"&&at==="during"||setup.die===at&&first;
const die=()=>{writeFileSync(join(setup.directory,"died"),"");log("died");if(setup.copies)process.kill(process.pid,"SIGKILL");process.exit(7);};
let copies:McpModelCopiesV1|undefined;
const custody=createLeaseCustodyV1(),holds:ResourceLease[]=[],control=new AbortController();
const take=async(resource:string)=>void holds.push(await custody.run(()=>acquireResourceLease({directory:setup.directory,resource,mode:"shared",signal:control.signal})));
const environment:NodeJS.ProcessEnv={...process.env};
const output={write:(line:string)=>{
 const usable=line.includes('"type":"usable"');
 if((setup.copies?line.includes('"type":"ready"'):usable)&&dies("during"))return process.stdout.write(line,die);
 if(usable||line.includes('"type":"ready"'))log(usable?"usable":"ready");
 return process.stdout.write(line);
}} as unknown as NodeJS.WritableStream;
let confirmed=0;
const paths=(setup.heads??[]).map(name=>join(setup.directory,name+".head.json"));
const read=()=>paths.map(path=>({path,stamp:readMcpModelHeadStampV1(path)??""}));
const original=join(setup.directory,"original.json");
if(!existsSync(original))writeFileSync(original,JSON.stringify(read()));
const heads:{path:string;stamp:string}[]=setup.stale?JSON.parse(readFileSync(original,"utf8")):read();
if(paths.length)environment.SEMIO_MCP_COMPONENT_MODELS=heads.map(head=>head.stamp).join(",");
log("started");
const status=await serveMcpPreparerV1({
 claims:()=>custody.held().flatMap(row=>row.mode==="shared"?[{...row,mode:row.mode}]:[]),
 facts:command=>({heads,copy:setup.copy,fingerprint:createMcpPublicationProbeV1({}).fingerprint(setup.watch??command),...setup.watch?{watch:setup.watch}:{}}),
 stage:async(_progress,signal,serving,admitOnly)=>{
  log(admitOnly?"admits":"builds");
  if(setup.copies){
   const{root,source,files}=setup.copies;
   copies=await custody.run(()=>createMcpModelCopyStoreV1(root).take([{pluginId:"sketch",root:source,files,recheck:async()=>{}}],{signal,remainingMilliseconds:()=>null,publish:async()=>{},yieldContinuation:async()=>{}}));
   environment.SEMIO_MCP_COMPONENT_MODELS=JSON.stringify({models:[{pluginId:"sketch",root:copies!.roots[0]}]});
   log("copied");
  }
  if(dies("before"))die();
  if(existsSync(join(setup.directory,"refuse"))){log("refused");return 1;}
  if(setup.stage==="hang")await new Promise((_,refuse)=>signal.addEventListener("abort",()=>refuse(signal.reason),{once:true}));
  await take(setup.resource);log("claimed");
  if(setup.gate&&existsSync(join(setup.directory,"hold")))while(existsSync(join(setup.directory,"hold")))await Bun.sleep(20);
  if(!setup.copies)serving();
  if(setup.stage==="hold")await new Promise((_,refuse)=>signal.addEventListener("abort",()=>refuse(signal.reason),{once:true}));
  return 0;
 },
 models:async missing=>{await take("artifact:"+missing.pluginId);environment.SEMIO_MCP_COMPONENT_MODELS=JSON.stringify([missing.pluginId]);log("modelled");return true;},
 command:()=>setup.command,args:setup.args,cwd:setup.directory,env:environment,input:process.stdin,output:output as never,
 onChildSettled:()=>{
  if(dies("after"))die();
  if(++confirmed===2&&setup.letGo){for(const hold of holds)hold.release();log("let-go");}
 },
});
await copies?.release();
log("ended");
process.exit(status);
