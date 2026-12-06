import {startAdmissionBrokerV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts";
import {createGrantGrowthPortV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts";
import assert from "node:assert/strict";
import {existsSync,readFileSync,readdirSync} from "node:fs";
import {join} from "node:path";
import {spawn,spawnSync} from "node:child_process";
import {setTimeout as delay} from "node:timers/promises";
const [wrapper,compiler,work]=process.argv.slice(2) as [string,string,string],directory=process.env.SEMIO_HOST_CAPACITY_DIRECTORY!;
const mib=1048576,rows=()=>readdirSync(join(directory,"grants")).filter(n=>n.endsWith(".json")).map(n=>JSON.parse(readFileSync(join(directory,"grants",n),"utf8")));
async function until<T>(f:()=>T|undefined):Promise<T>{const deadline=Date.now()+15000;while(Date.now()<deadline){const v=f();if(v!==undefined)return v;await delay(20);}throw Error("physical proof timed out");}
let child:ReturnType<typeof spawn>|undefined,finish:Promise<number|null>|undefined,grantId="",grantPid=0,observed=false;
const port=createGrantGrowthPortV1();
const growth={...port,local:()=>({origin:"local",totalMegabytes:8192,floorMegabytes:2048,interactiveReserveMegabytes:0,budgetBasisPoints:10000}),fleet:()=>undefined};
const history=new Map([["fixture@fixture|host|release|bin",[{v:1 as const,key:"fixture@fixture|host|release|bin",peakRssBytes:512*mib,outputBytes:0,wallMs:1,cpuMs:1,remainingMs:0,atMs:1}]]]);
const broker=await startAdmissionBrokerV1({physicalBytes:8*1024*mib,totalBytes:8*1024*mib,reserveBytes:0,parentMemoryAllowanceBytes:128*mib,growth,history,strictFinals:true,available:()=>7*1024*mib,warden:()=>"calm",cancels:()=>[],log:l=>process.stderr.write(l+"\n"),onGrowthRevoked:async(reason)=>{
 assert.equal((reason as Error).cause,"interrupted");process.kill(grantPid,0);
 assert.ok(child?.pid&&finish);assert.ok(existsSync(join(directory,"grants",grantId+".json")));process.kill(child.pid,0);observed=true;await delay(200);assert.ok(existsSync(join(directory,"grants",grantId+".json")));child.kill("SIGTERM");await finish;
}});
broker.registerPass({id:"fixture",profile:"release",target:"host"});
try{
 child=spawn(wrapper,[compiler,"--crate-name","fixture","--crate-type","bin","--emit","link","--out-dir",work,join(work,"unit.rs")],{cwd:work,env:{...process.env,SEMIO_BUILD_BROKER:broker.endpoint,SEMIO_BUILD_PASS:"fixture",CARGO_PRIMARY_PACKAGE:"1",CARGO_PKG_NAME:"fixture",CARGO_PKG_VERSION:"1.0.0"},stdio:["ignore","pipe","pipe"]});
 let stderr="";child.stderr!.on("data",x=>stderr+=x);finish=new Promise((resolve,reject)=>{child!.once("error",reject);child!.once("close",resolve)});
 const grant=await until(()=>rows().find(r=>r.operation==="cargo-growth"));grantId=grant.id;grantPid=grant.pid;
 const pids=await until(()=>existsSync(join(work,"pids.json"))?JSON.parse(readFileSync(join(work,"pids.json"),"utf8")):undefined);
 const executable=await until(()=>{const probe=spawnSync(process.env.PROOF_PYTHON!,["-c","import ctypes,sys; p=ctypes.CDLL('/usr/lib/libproc.dylib'); b=ctypes.create_string_buffer(4096); p.proc_pidpath(int(sys.argv[1]),b,len(b)); print(b.value.decode())",String(pids[0])],{encoding:"utf8"});return probe.stdout.trim().endsWith("/bin/rustc")?probe.stdout.trim():undefined;});
 process.kill(pids[0],0);process.kill(pids[1],0);process.kill(grant.pid,"SIGINT");
 const status=await finish;assert.ok(observed);await until(()=>rows().length===0?true:undefined);
 for(const pid of pids){try{process.kill(pid,0);throw Error(`compiler remains ${pid}`);}catch(e){if((e as NodeJS.ErrnoException).code!=="ESRCH")throw e;}}
 assert.equal(status,143);assert.equal(broker.stats().running,0);console.log(JSON.stringify({status,grantId,pids,executable,retainedDuringRevocation:observed,grantRetired:true,stderr}));
}finally{if(child?.exitCode===null){child.kill("SIGTERM");if(finish)await finish;}await broker.close();}
