import {expect,test} from "bun:test";
import {spawn} from "node:child_process";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import {withCargoJobPoolV1,type CargoJobPoolOptionsV1} from "../../🟦️.ts";

const probe=`
const fs=require("node:fs");
const env=process.env,flags=env.CARGO_MAKEFLAGS??env.MAKEFLAGS??"",match=/--jobserver-auth=(\\S+)/.exec(flags),auth=match?match[1]:null;
let published=null;
if(auth&&auth.startsWith("fifo:")&&!auth.includes("/inherited/")){
 const path=auth.slice(5),fd=fs.openSync(path,fs.constants.O_RDWR|fs.constants.O_NONBLOCK),wanted=Number(process.argv[2]),deadline=Date.now()+3000,buffer=Buffer.alloc(1);
 for(;;){
  let count=0;
  for(;;){try{if(fs.readSync(fd,buffer,0,1,null)!==1)break;count++;}catch(error){if(error.code==="EAGAIN")break;throw error;}}
  if(count>0)fs.writeSync(fd,Buffer.alloc(count,"+"));
  published=count;
  if(count>=wanted||Date.now()>deadline)break;
  Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,20);
 }
}
process.stdout.write(JSON.stringify({auth:auth===null?"none":auth.startsWith("fifo:")&&auth.includes("/inherited/")?"inherited":auth.startsWith("fifo:")?"fifo":"other",buildJobs:env.CARGO_BUILD_JOBS??null,published}));
`;

(process.platform==="win32"?test.skip:test)("a Cargo spawned under the pool receives the jobserver and follows its growth (fixture)",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"growth-spawn-")),script=join(directory,"probe.cjs");
 writeFileSync(script,probe);
 try{
  for(const row of fixture.cases){
   const ports:CargoJobPoolOptionsV1["ports"]=row.growth==="none"?undefined:{
    target:async()=>(row as {target?:number}).target??1,unitMegabytes:()=>512,
    hold:async request=>row.growth==="refused"?{granted:false,reason:"refused"}:{granted:true,megabytes:request.megabytes,release:()=>undefined,revoked:new AbortController().signal},
   };
   const expectedPublished=row.expect.published===null?0:row.expect.published;
   const seen=await withCargoJobPoolV1({environment:{...row.environment,CARGO_BUILD_JOBS:row.environment.CARGO_BUILD_JOBS},granted:row.granted,...ports?{ports}:{}},async environment=>{
    const child=await new Promise<{status:number|null;stdout:string;stderr:string}>(accept=>{const process_=spawn(process.execPath,[script,String(expectedPublished)],{env:{...environment,PATH:process.env.PATH} as Record<string,string>});let stdout="",stderr="";process_.stdout.on("data",chunk=>{stdout+=chunk;});process_.stderr.on("data",chunk=>{stderr+=chunk;});process_.once("close",status=>accept({status,stdout,stderr}));});
    expect(child.status,child.stderr).toBe(0);
    return JSON.parse(child.stdout) as {auth:string;buildJobs:string|null;published:number|null};
   });
   expect({name:row.name,auth:seen.auth,buildJobs:seen.buildJobs,published:seen.published}).toEqual({name:row.name,auth:row.expect.auth,buildJobs:row.expect.buildJobs,published:row.expect.published});
  }
 }finally{rmSync(directory,{recursive:true,force:true});}
},60000);
