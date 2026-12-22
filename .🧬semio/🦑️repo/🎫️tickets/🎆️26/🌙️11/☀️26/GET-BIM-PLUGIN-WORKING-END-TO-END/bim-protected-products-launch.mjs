import {lstatSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {acquireQueuedResourceLease} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/🟦️.ts";
const home=process.cwd(), directory=join(home,".cache/b/p"), namespace=join(home,".cache/b/l/m/data");
const controller=new AbortController();
const lease=await acquireQueuedResourceLease({directory:namespace,resource:"native-fixed-image:"+directory,mode:"shared",sharedCohort:true,signal:controller.signal,timeoutMs:10000});
let retained=true;
const release=()=>{if(retained){retained=false;lease.release();}};
try {
 const anchorPath=join(directory,"fixed.dir"), receiptPath=join(directory,"image.json");
 const facts=lstatSync(anchorPath), receipt=JSON.parse(readFileSync(receiptPath)), anchor=JSON.parse(readFileSync(anchorPath));
 if(!facts.isFile()||facts.isSymbolicLink()||anchor.kind!=="directory-partition"||receipt.dev!==facts.dev||receipt.ino!==facts.ino) throw Error("Exact directory products backing required");
 const env={...process.env,BUN_OPTIONS:"--smol",SEMIO_LANGUAGE:"en",SEMIO_REPO_SELF_REINSTALL:"off",SEMIO_OFFLOAD:"never",SEMIO_UNIT_CACHE_REMOTE:"off",SEMIO_NATIVE_STORAGE_PREFER:"declared-envelope",CARGO_BUILD_JOBS:"1"};
 const [sourceCut,emitterPin,...unexpected]=process.argv.slice(2);
 if(!/^[a-f0-9]{64}$/u.test(sourceCut??"")||unexpected.length||emitterPin!==undefined&&!/^[a-f0-9]{64}(?::[a-f0-9]{64}){2}$/u.test(emitterPin)) throw Error("Exact source cut and optional published emitter digest triple required");
 const emitter=emitterPin===undefined?[]:["--published-emitter",emitterPin];
 const child=Bun.spawn(["repo","dev","playground","bim","react","prototype",...emitter,"--source-cut="+sourceCut],{env,stdio:["ignore","inherit","inherit"]});
 const stop=()=>child.kill("SIGINT");
 const yieldImage=()=>{release();console.log(JSON.stringify({retainedProducts:false,launcherPid:child.pid}));};
 process.on("SIGINT",stop);process.on("SIGTERM",stop);process.once("SIGUSR2",yieldImage);
 console.log(JSON.stringify({retainedProducts:true,productsInode:facts.ino,wrapperPid:process.pid,launcherPid:child.pid,cargoJobs:env.CARGO_BUILD_JOBS}));
 try{process.exitCode=await child.exited;}finally{process.off("SIGINT",stop);process.off("SIGTERM",stop);process.off("SIGUSR2",yieldImage);}
}finally{release();controller.abort();}