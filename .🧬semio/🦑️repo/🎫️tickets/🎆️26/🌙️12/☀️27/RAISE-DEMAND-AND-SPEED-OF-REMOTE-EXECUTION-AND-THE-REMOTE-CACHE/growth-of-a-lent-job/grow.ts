/** 🌱️ Writes the grant of a lent job as the remote worker does (`tryHoldHostCapacityV1`, private ledger directory) and lets the installed native `repo` ask for supplemental memory inside it, as the compiler broker of a carried build does. Prints the grant row, the exit and what the native side says. GROW_PATCH (JSON) changes fields of the row before the native side reads it, `null` removes one. Usage: bun grow.ts <private directory> [case: lent|orphan|plain] [extra MB] */
import {spawn} from "node:child_process";
import {mkdirSync,readdirSync,readFileSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
const root=resolve(import.meta.dir,"../../../../../../../.."),at=(path:string)=>import(join(root,path));
const gate=await at("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts"),{BUILD_HOST_CAPACITY_POLICY_V1:policy}=await at("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🎛️control/🟦️.ts");
const directory=resolve(process.argv[2]!),kind=process.argv[3]??"lent",extra=process.argv[4]??"16";mkdirSync(directory,{recursive:true});
const stop=new AbortController(),control={signal:stop.signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:async()=>undefined};
const sample=async()=>({host:{version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes:9000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:1000,openFilesMaximum:200000,attachedImages:0},swappedOutMegabytes:null});
const clean=Object.fromEntries(Object.entries(process.env).filter(([name])=>!name.startsWith("SEMIO_HOST_CAPACITY")));
const native=(environment:Record<string,string|undefined>)=>new Promise<string>(done=>{
 const repo=process.env.GROW_REPO??join(process.env.HOME!,".local/bin/repo"),child=spawn(repo,["--hold-capacity-growth-v1","growprobe01",extra,extra],{env:{...environment,SEMIO_HOST_CAPACITY_DIRECTORY:directory,SEMIO_TOOL_REPO:repo,SEMIO_DEBUG_INVALID:"1"} as NodeJS.ProcessEnv,cwd:root,stdio:["pipe","pipe","pipe"]});
 let text="";child.stdout.on("data",part=>{text+="OUT "+part;child.stdin.end();});child.stderr.on("data",part=>{text+="ERR "+part;});const timer=setTimeout(()=>{text+="[ended after 25 s]";child.stdin.end();setTimeout(()=>child.kill("SIGKILL"),3000);},25000);
 child.on("close",code=>{clearTimeout(timer);done(`exit ${code}\n${text.slice(0,3000)}`);});});
const result=await gate.tryHoldHostCapacityV1({directory,policy,control,environment:clean,now:Date.now,sample,learn:async()=>undefined,observe:async()=>400,request:{id:gate.newHostCapacityIdV1(),operation:"remote-execution",label:"fleet:action",priority:"lent",minimumJobs:1,preferredJobs:1,fixedMegabytes:3200,perJobMegabytes:0,cpuPerJob:1,retainReservation:true}},async(handle:{environment:Record<string,string|undefined>})=>{
 if(process.env.GROW_PATCH)for(const name of readdirSync(join(directory,"grants")).filter(name=>/^[\w-]+\.json$/u.test(name))){const path=join(directory,"grants",name),row={...JSON.parse(readFileSync(path,"utf8")),...JSON.parse(process.env.GROW_PATCH)};writeFileSync(path,JSON.stringify(row,(_,value)=>value===null&&_!=="observedMegabytes"?undefined:value));}
 for(const name of readdirSync(join(directory,"grants")))console.log(name,readFileSync(join(directory,"grants",name),"utf8").slice(0,1500));
 console.log("environment",Object.fromEntries(Object.entries(handle.environment).filter(([name])=>name.startsWith("SEMIO_HOST"))));
 if(process.env.GROW_RUN){const words=JSON.parse(process.env.GROW_RUN) as string[],child=spawn(words[0]!,words.slice(1),{env:{...handle.environment,SEMIO_HOST_CAPACITY_DIRECTORY:directory,SEMIO_REPO_SELF_REINSTALL:"off"} as NodeJS.ProcessEnv,cwd:process.env.GROW_CWD??root,stdio:"inherit"});console.log("run exit",await new Promise(done=>child.on("close",done)));for(const name of readdirSync(join(directory,"grants")).filter(name=>/^[\w-]+\.json$/u.test(name)))console.log("after",readFileSync(join(directory,"grants",name),"utf8").slice(0,900));return;}
 console.log(await native(kind==="orphan"?clean:handle.environment));
});
console.log("admitted",result.admit,result.reason??"");if(result.admit)await result.finished;process.exit(0);
