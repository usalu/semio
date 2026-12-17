import assert from "node:assert/strict";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {SemioStoreV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/🗄️store/🟦️.ts";
import type {SemioPortsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/🏁️scheduler/🟦️.ts";
import type {SemioEntryV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/🟦️.ts";
import type {BuildGraphV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📋️model/🟦️.ts";
import cases from "./semio-flight-result-regression.json" with {type:"json"};

const validate=new Ajv().compile({type:"object",additionalProperties:false,required:["version","cases"],properties:{
 version:{const:1},cases:{type:"array",minItems:4,items:{type:"object",additionalProperties:false,required:["hold","output"],properties:{hold:{type:"boolean"},output:{type:"boolean"}}}}
}});
assert.equal(validate(cases),true);
const scheduler=process.env.SEMIO_ACTION_FLIGHT_SCHEDULER_PROBE==="1"?(await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/🏁️scheduler/🟦️.ts")).runSemioTasksV1:undefined;
const root=mkdtempSync(join(realpathSync(process.argv[2]!),"fr-")),db=new Database(":memory:");
const oracle=db.query("select count(*) as executions,group_concat(status) as transitions from (select json_extract(value,'$.status') as status from json_each(?1) order by key) where status in ('executed','restored')");
const executed=db.query("select count(*) as executions from json_each(?1) where value='executed'");
try{
 const regressions:unknown[]=[];
 for(const [index,row] of cases.cases.entries()){
  const source=join(root,String(index),"owner"),target=join(root,String(index),"late"),path="app/out.txt",content="accepted action output";
  mkdirSync(join(source,"app"),{recursive:true});mkdirSync(join(target,"app"),{recursive:true});
  const started=Promise.withResolvers<void>(),observedMiss=Promise.withResolvers<void>(),published=Promise.withResolvers<void>(),lateDone=Promise.withResolvers<void>();
  let publications=0;
  class Store extends SemioStoreV1 {
   async publish(entry:SemioEntryV1){
    const first=++publications===1;
    await super.publish(entry);
    if(first){
     published.resolve();
     if(row.hold)await lateDone.promise;
    }
   }
  }
  const store=new Store(join(root,String(index),"cache"),{timing:{lockPollMilliseconds:5}}),signals={signal:AbortSignal.timeout(5000)};
  const graph:BuildGraphV1={version:1,projects:{app:{name:"app",root:"app",targets:{build:{
   execution:{kind:"command",command:"produce"},cache:true,inputs:[],outputs:row.output?[path]:[],
  }}}},dependencies:[]};
  const request={tasks:["app:build"]},invoked:string[]=[];
  const ports=(workspace:string,owner:boolean,ownerDone?:Promise<unknown>):SemioPortsV1=>({
   store,workspace,environment:{},inventory:async()=>[],now:Date.now,write:()=>{},
   remote:{get:async()=>{
    if(!owner){observedMiss.resolve();await (row.hold?published.promise:ownerDone);}
    return undefined;
   },put:async()=>{}},
   execute:async()=>{
    invoked.push(owner?"owner":"late");
    if(owner){started.resolve();await observedMiss.promise;}
    if(row.output)writeFileSync(join(workspace,path),content);
    return {exitCode:0};
   },
  });
  const execute=(workspace:string,owner:boolean)=>async(_owner:boolean,held:AbortSignal,entry?:SemioEntryV1)=>{
   if(entry){await store.restore(workspace,entry,held);return {status:"restored",source:"local",digest:entry.digest};}
   invoked.push(owner?"owner":"late");
   if(row.output)writeFileSync(join(workspace,path),content);
   const captured=await store.capture(workspace,"app:build","a".repeat(64),row.output?[path]:[],true,held);
   await store.publish(captured.entry);
   return {status:"executed",digest:captured.entry.digest};
  };
  let results:{exitCode:number;tasks:readonly {status:string;source?:string;digest?:string}[]}[];
  if(scheduler){
   const first=scheduler(graph,request,ports(source,true),signals);
   await started.promise;
   const second=scheduler(graph,request,ports(target,false,first),signals).finally(()=>lateDone.resolve());
   results=await Promise.all([first,second]);
  }else{
   const key="a".repeat(64),first=store.withFlight(key,signals.signal,execute(source,true));
   await (row.hold?published.promise:first);
   const second=store.withFlight(key,signals.signal,execute(target,false)).finally(()=>lateDone.resolve());
   results=(await Promise.all([first,second])).map(task=>({exitCode:0,tasks:[task]}));
  }
  const statuses=results.map(result=>result.tasks[0]?.status);
  const picked=oracle.get(JSON.stringify(results.map(result=>result.tasks[0]))) as {executions:number;transitions:string};
  const alternative=executed.get(JSON.stringify(statuses)) as {executions:number};
  const bytes=row.output&&existsSync(join(target,path))?readFileSync(join(target,path),"utf8"):null;
  if(invoked.join(",")!=="owner"||picked.transitions!=="executed,restored"||alternative.executions!==1||results.some(result=>result.exitCode!==0)
   ||results[1].tasks[0]?.source!=="local"||results[0].tasks[0]?.digest!==results[1].tasks[0]?.digest||bytes!==(row.output?content:null)){
   regressions.push({row,statuses,invoked,publications,bytes});
  }
 }
 assert.deepEqual(regressions,[]);
 console.log(JSON.stringify({singleFlightCases:cases.cases.length}));
}finally{db.close();rmSync(root,{recursive:true,force:true});}
