import {spawn} from "node:child_process";
import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {distributeTaskGraphV1,type DistributionPlanV1} from "../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/📤️distribute/🟦️.ts";

const [target,concurrencyText="10",pattern="^@semio-tech/(framework-os-dev:(prepare|activate)-|s-dev-composition:generate$|assets:build$)"]=process.argv.slice(2);
if(!target)throw Error("usage: bun play-distribute.ts <project:target> [concurrency] [remotable-regexp]");
const root=process.cwd(),out=join(root,"🗑️generated","play"),repo=(args:string[],inherit=false)=>new Promise<{code:number;stdout:string}>(done=>{
 const child=spawn("env",["-u","SEMIO_SEALED_PARTITION_PIN","-u","SEMIO_SEALED_PARTITION_DIGEST","-u","SEMIO_SEALED_PARTITION_ROOT","-u","SEMIO_SEALED_WORKSPACE_ROOT","repo",...args,"--language=en"],{cwd:root,stdio:["ignore","pipe",inherit?"inherit":"pipe"]});
 let stdout="";child.stdout.on("data",chunk=>{stdout+=chunk;});child.on("close",code=>done({code:code??1,stdout}));
});
mkdirSync(out,{recursive:true});
const planned=await repo(["run",target,"--dry-run"]);
if(planned.code!==0)throw Error("dry run failed: "+planned.stdout.slice(-400));
const plan=JSON.parse(planned.stdout.slice(planned.stdout.indexOf("{"))) as DistributionPlanV1&{selected:string[]},remotable=new RegExp(pattern,"u"),roots=new Set(plan.selected);
const records=await distributeTaskGraphV1({plan,concurrency:Number(concurrencyText),remotable:id=>!roots.has(id)&&remotable.test(id),run:async(id,remote,signal)=>{
 if(remote){
  const answer=await repo(["fleet","run","--on=any","run","--exclude-dependencies",id]);
  const worker=/worker[ :=]+([A-Za-z0-9._-]+)/u.exec(answer.stdout)?.[1];
  if(answer.code===0)return{where:"remote" as const,...worker===undefined?{}:{worker}};
 }
 signal.throwIfAborted();
 const local=await repo(["run",id,"--exclude-dependencies"],true);
 if(local.code!==0)throw Error(`${id} failed locally`);
 return{where:"local" as const};
}});
writeFileSync(join(out,"play-distribute-records.json"),JSON.stringify(records,null,1));
const perWorker:Record<string,number>={};for(const row of records)perWorker[row.worker??row.where]=(perWorker[row.worker??row.where]??0)+1;
console.log(JSON.stringify({tasks:records.length,remote:records.filter(row=>row.where==="remote").length,perWorker},null,1));
