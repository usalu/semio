import {spawn} from "node:child_process";
import {mkdirSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";

const [seal,digest,out,...peers]=process.argv.slice(2),here=dirname(fileURLToPath(import.meta.url));
mkdirSync(out,{recursive:true});
const run=(program,args,milliseconds)=>new Promise(done=>{
 const child=spawn(program,args,{stdio:["ignore","pipe","pipe"]});let stdout="",stderr="";
 const timer=setTimeout(()=>child.kill("SIGKILL"),milliseconds);
 child.stdout.on("data",chunk=>{stdout+=chunk;});child.stderr.on("data",chunk=>{stderr+=chunk;});
 child.on("close",status=>{clearTimeout(timer);done({status,stdout,stderr});});
});
const json=text=>{const start=text.indexOf("{");try{return JSON.parse(text.slice(start));}catch{return null;}};
const free=async peer=>{const ran=await run("repo",["fleet","mesh","call",peer,"status","--json"],120_000),answer=json(ran.stdout);return answer?.result?.diskFreeBytes??answer?.answer?.result?.diskFreeBytes??null;};
async function one(peer){
 const row={peer};
 row.before=await free(peer);
 const push=await run(process.execPath,[join(here,"emergency-gate-push.mjs"),peer,seal,digest],700_000);row.push=json(push.stdout)??{status:push.status,stderr:push.stderr.slice(0,200)};
 const collect=await run("repo",["fleet","mesh","call",peer,"collect","--json"],600_000),answer=json(collect.stdout);
 row.collect={status:collect.status,result:answer?.answer?.result??answer?.result??null,notice:answer?.answer?.notice?.en??null,raw:answer===null?collect.stdout.slice(0,400):undefined};
 row.after=await free(peer);
 writeFileSync(join(out,peer+".json"),JSON.stringify(row,null,1));
 return row;
}
const queue=[...peers];
await Promise.all(Array.from({length:4},async()=>{for(let peer=queue.shift();peer!==undefined;peer=queue.shift())await one(peer).catch(error=>writeFileSync(join(out,peer+".json"),JSON.stringify({peer,error:String(error)})));}));
