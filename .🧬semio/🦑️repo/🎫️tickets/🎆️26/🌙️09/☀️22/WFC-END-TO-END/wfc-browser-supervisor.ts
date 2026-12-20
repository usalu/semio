import {spawn,type ChildProcess} from "node:child_process";
import {closeSync,mkdirSync,openSync} from "node:fs";
import {createServer} from "node:net";
import {resolve} from "node:path";
import cases from "./wfc-browser-cases.json";

const ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️22/WFC-END-TO-END";
const expected={bitmap:6041,grid2d:6042,wfc2d:6043,grid3d:6044,wfc3d:6045} as const;
export const plan=Object.entries(expected).map(([variant,port])=>{
 const matches=cases.variants.filter(row=>row.variant===variant);
 if(matches.length!==1||matches[0]!.port!==port)throw Error("Scenario port disagrees: "+variant);
 const url=`http://127.0.0.1:${port}/`;
 return {variant,port,url,serve:["dev","playground",variant,"react","prototype"],scenario:["dev","time-travel","--activated","--universal","--variant",variant,"--serve",url,"--renderer","react","--locales","en,de","--only","101,102,103,9","--scenario",ticket+"/wfc-browser-"+variant+".ts","--out",ticket+"/🗑️generated/browser-"+variant]};
});
export type Row=typeof plan[number];
type Owned={alive:()=>boolean;stop:()=>Promise<void>};
export type Runtime={free:(port:number)=>Promise<boolean>;launch:(row:Row)=>Promise<Owned>;probe:(url:string)=>Promise<boolean>;pause:()=>Promise<void>;scenario:(row:Row)=>Promise<number>;cancelled:()=>boolean};

export async function runVariant(row:Row,world:Runtime):Promise<number>{
 if(!await world.free(row.port))throw Error(`Port ${row.port} is occupied; ownership and variant cannot be verified`);
 const serve=await world.launch(row);
 try{
  for(;;){
   if(world.cancelled())throw Error("Cancelled");
   if(!serve.alive())throw Error(`Playground ${row.variant} exited before readiness`);
   if(await world.probe(row.url)){if(!serve.alive())throw Error(`Playground ${row.variant} exited at readiness`);return await world.scenario(row);}
   await world.pause();
  }
 }finally{await serve.stop();}
}

async function main():Promise<void>{
 const flags=process.argv.slice(2);
 if(flags.some(flag=>flag!=="--dry-run"&&flag!=="--grid2d")||new Set(flags).size!==flags.length)throw Error("Supported options are --dry-run and --grid2d");
 if(new Set(plan.map(row=>row.port)).size!==plan.length)throw Error("Scenario port collision");
 const requested=plan.filter(row=>(row.variant==="grid2d")===flags.includes("--grid2d"));
 for(const row of requested)if(!await Bun.file(resolve(row.scenario[row.scenario.indexOf("--scenario")+1]!)).exists())throw Error("Scenario module missing: "+row.variant);
 if(flags.includes("--dry-run")){console.log(JSON.stringify({version:1,sequential:true,commands:requested},null,2));return;}
 mkdirSync(ticket+"/🗑️generated",{recursive:true});
 let current:ChildProcess|undefined,stopped=false,failed=false;
 const cancel=()=>{stopped=true;current?.kill("SIGINT");};process.once("SIGINT",cancel);process.once("SIGTERM",cancel);
 const alive=(child:ChildProcess)=>child.exitCode===null&&child.signalCode===null;
 const wait=(child:ChildProcess)=>new Promise<number>(done=>{child.once("error",()=>done(1));child.once("exit",(code,signal)=>done(code??(signal?1:0)));});
 const world:Runtime={
  free:port=>new Promise(done=>{const server=createServer();server.once("error",()=>done(false));server.listen(port,"127.0.0.1",()=>server.close(()=>done(true)));}),
  launch:async row=>{
   const fd=openSync(ticket+"/🗑️generated/browser-"+row.variant+"-serve.log","w");let child:ChildProcess;
   try{child=spawn("repo",row.serve,{stdio:["ignore",fd,fd],env:{...process.env,SEMIO_LANGUAGE:"en",S_OS_PORT:String(row.port)}});}finally{closeSync(fd);}
   current=child;const ended=wait(child);let exited=false;void ended.then(()=>{exited=true;});
   return {alive:()=>!exited&&alive(child),stop:async()=>{if(!exited&&alive(child)){child.kill("SIGINT");const settled=await Promise.race([ended.then(()=>true),Bun.sleep(10000).then(()=>false)]);if(!settled&&alive(child)){child.kill("SIGKILL");await ended;}}if(current===child)current=undefined;}};
  },
  probe:async url=>{try{const response=await fetch(url,{signal:AbortSignal.timeout(3000)});return response.ok&&(response.headers.get("content-type")??"").includes("text/html")&&(await response.text()).toLowerCase().includes("<html");}catch{return false;}},
  pause:()=>Bun.sleep(1000),
  scenario:async row=>{const child=spawn("repo",row.scenario,{stdio:"inherit",env:{...process.env,SEMIO_LANGUAGE:"en"}});current=child;const status=await wait(child);current=undefined;return status;},
  cancelled:()=>stopped,
 };
 try{for(const row of requested){if(stopped)break;console.log(`[wfc-browser] starting ${row.variant} on ${row.port}`);try{const status=await runVariant(row,world);if(status!==0){failed=true;console.error(`[wfc-browser] ${row.variant} exited ${status}`);}}catch(error){failed=true;console.error(`[wfc-browser] ${row.variant}: ${error instanceof Error?error.message:String(error)}`);}}}
 finally{process.removeListener("SIGINT",cancel);process.removeListener("SIGTERM",cancel);}
 process.exitCode=stopped?130:failed?1:0;
}
if(import.meta.main)await main();
