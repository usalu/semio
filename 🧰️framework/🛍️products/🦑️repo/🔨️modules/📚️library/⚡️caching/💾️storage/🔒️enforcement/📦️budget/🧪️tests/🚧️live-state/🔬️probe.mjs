import * as fs from "node:fs";
import {writeFileSync,appendFileSync,truncateSync,openSync,createWriteStream,mkdirSync,mkdtempSync,renameSync,copyFileSync,linkSync,symlinkSync,unlinkSync,rmSync,writeFile,readFileSync} from "node:fs";
import {writeFile as promisedWriteFile,rm as promisedRm} from "node:fs/promises";
import {spawnSync,execFileSync} from "node:child_process";
import {createRequire} from "node:module";
import {dirname,join} from "node:path";
import {tmpdir} from "node:os";

const [root,mode,fixture]=process.argv.slice(2),at=value=>typeof value==="string"?join(root,value):value;
const calls={writeFileSync,appendFileSync,truncateSync,openSync,mkdirSync,mkdtempSync,renameSync,copyFileSync,linkSync,symlinkSync,unlinkSync,rmSync,
 createWriteStream:path=>createWriteStream(path),"promises.writeFile":promisedWriteFile,"promises.rm":promisedRm,
 writeFile:(path,data)=>new Promise((resolve,reject)=>writeFile(path,data,error=>error?reject(error):resolve())),
 "require.writeFileSync":(...args)=>createRequire(import.meta.url)("fs").writeFileSync(...args),
 "Bun.write":(path,data)=>Bun.write(path,data),"Bun.file.delete":path=>Bun.file(path).delete()};
const attempt=async work=>{try{await work();return "done";}catch(error){return error.code==="SEMIO_LIVE_STATE"?error.message:"failed "+error.message;}};
const out={};
if(mode==="cases"){
 out.cases=[];
 for(const row of JSON.parse(readFileSync(fixture,"utf8")).cases)out.cases.push(await attempt(()=>calls[row.call](...row.arguments.map((value,index)=>index===1&&(row.call==="writeFileSync"||row.call==="appendFileSync"||row.call==="Bun.write"||row.call==="writeFile"||row.call==="promises.writeFile"||row.call==="require.writeFileSync"||row.call==="openSync")?value:at(value)))));
}else if(mode==="store"){
 const {writes,handed,starters}=JSON.parse(readFileSync(fixture,"utf8")).store,place=value=>value===null||value===""?value:join(root,value);
 out.writes=[];out.handed=[];out.starters=[];
 for(const row of writes)out.writes.push(await attempt(()=>calls[row.call](...row.arguments.map((value,index)=>index===1?value:at(value)))));
 const program=join(root,"live/tools/📜️reader.mjs");
 mkdirSync(dirname(program),{recursive:true});writeFileSync(program,"");
 const environmentOf=row=>row.by==="environment"&&row.value!==null?{...process.env,SEMIO_FLEET_STORE_ROOT:place(row.value)}:{...process.env};
 const argumentsOf=row=>row.by==="--store"?["--store",place(row.value)]:row.by==="--store="?["--store="+place(row.value)]:[];
 for(const row of handed)out.handed.push(await attempt(()=>Bun.spawnSync([process.execPath,program,...argumentsOf(row)],{env:environmentOf(row)})));
 const env={...process.env,SEMIO_FLEET_STORE_ROOT:join(root,"store")},starts={"Bun.spawnSync":()=>Bun.spawnSync([process.execPath,program],{env}),spawnSync:()=>spawnSync(process.execPath,[program],{env}),execFileSync:()=>execFileSync(process.execPath,[program],{env}),python:()=>Bun.spawnSync(["python3","-I","-c",""],{env})};
 for(const starter of starters)out.starters.push(await attempt(starts[starter]));
 const late=await Bun.$`${process.execPath} ${program}`.env(env).nothrow().quiet();
 out.start={exit:late.exitCode,said:String(late.stderr)};
}else if(mode==="children"){
 const target=join(root,"live/.cache/b/p/fixed.dir"),code=`require("fs").writeFileSync(${JSON.stringify(target)},"")`,run=result=>({exit:result.status??result.exitCode,said:String(result.stderr)});
 out.bun=run(Bun.spawnSync([process.execPath,"-e",code],{cwd:tmpdir()}));
 out["bun-fresh-environment-copy"]=run(spawnSync(process.execPath,["-e",code],{cwd:tmpdir(),env:{...process.env},encoding:"utf8"}));
 out.node=run(spawnSync("node",["-e",code],{cwd:tmpdir(),encoding:"utf8"}));
}else if(mode==="programs"){
 const target=join(root,"live/.cache/b/p/fixed.dir");
 out.programs=[];
 for(const row of JSON.parse(readFileSync(fixture,"utf8")).programs){
  const program=join(root,row.path),append=`require("fs").appendFileSync(${JSON.stringify(target)},"")`,child=`if(Bun.spawnSync([process.execPath,"-e",${JSON.stringify(append)}],{stderr:"inherit"}).exitCode)process.exit(1);`;
  mkdirSync(dirname(program),{recursive:true});writeFileSync(program,`import{appendFileSync}from"node:fs";appendFileSync(${JSON.stringify(target)},"");${child}`);
  const run=Bun.spawnSync([process.execPath,program],{cwd:tmpdir()});out.programs.push({exit:run.exitCode,said:String(run.stderr)});
 }
}else if(mode==="lease"){
 const directory=join(root,"live/.cache/b/l/m/data"),code=`const {acquireResourceLease}=await import(${JSON.stringify(fixture)});(await acquireResourceLease({directory:${JSON.stringify(directory)},resource:"proof",mode:"exclusive",signal:new AbortController().signal,timeoutMs:1000})).release();`,run=result=>({exit:result.exitCode,said:String(result.stderr)});
 out.lease=run(Bun.spawnSync([process.execPath,"-e",code],{cwd:tmpdir()}));
 out.plain=run(Bun.spawnSync([process.execPath,"-e",`require("fs").writeFileSync(${JSON.stringify(join(directory,"plain"))},"")`],{cwd:tmpdir()}));
}else{
 const {repositoryCachePartitionRootDataV1}=await import(fixture),temporary=mkdtempSync(join(tmpdir(),"incident-"));
 process.env.SEMIO_WORKSPACE_ROOT=temporary;
 out.backing=join(repositoryCachePartitionRootDataV1(temporary,"products"),"..","fixed.dir");
 out.verdict=await attempt(()=>writeFileSync(out.backing,""));
 rmSync(temporary,{recursive:true,force:true});
}
process.stdout.write(JSON.stringify(out));
