import {spawn,spawnSync} from "node:child_process";
import {existsSync,mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";

/** 🔬 The third-party oracle for everything about job-token pools: the `jobserver` crate, the code Cargo, rustc and `cc` run to find the pool. The probe asks it for a client the way rustc does (pipes must be pipes) and counts the tokens that are free (`try_acquire`, or `available` where a pipe does not support it, as on macOS), so its verdict says whether a pool is reachable and how many extra slots it offers. */
const MAIN=`use jobserver::Client;
fn text(value: Option<String>) -> String { match value { Some(value) => format!("{:?}", value), None => "null".to_string() } }
fn main() {
    let from = unsafe { Client::from_env_ext(true) };
    let variable = from.var.as_ref().map(|(name, _)| name.to_string());
    let pool = match &from.client {
        Ok(client) => {
            let mut held = Vec::new();
            let mut unsupported = false;
            while held.len() < 256 { match client.try_acquire() { Ok(Some(token)) => held.push(token), Ok(None) => break, Err(_) => { unsupported = true; break } } }
            let tokens = if unsupported { client.available().map(|count| count as i64).unwrap_or(-1) } else { held.len() as i64 };
            format!("{{\\"client\\":true,\\"tokens\\":{}}}", tokens)
        }
        Err(error) => format!("{{\\"client\\":false,\\"kind\\":\\"{:?}\\"}}", error.kind()),
    };
    println!("{{\\"variable\\":{},\\"numJobs\\":{},\\"pool\\":{}}}", text(variable), text(std::env::var("NUM_JOBS").ok()), pool);
}
`;

/** 🌍️ The environment of a Cargo run in a scratch directory: no repository configuration, no wrapper and no pool of a surrounding build leaks in. */
export function plainCargoEnvironmentV1(extra:Readonly<Record<string,string>>={}):NodeJS.ProcessEnv{
 const environment:NodeJS.ProcessEnv={...process.env};
 for(const name of["RUSTC_WRAPPER","RUSTC_WORKSPACE_WRAPPER","CARGO_BUILD_RUSTC_WRAPPER","MAKEFLAGS","CARGO_MAKEFLAGS","MFLAGS","CARGO_BUILD_JOBS","NUM_JOBS","SEMIO_UNIT_CACHE","SEMIO_UNIT_CACHE_ROOT","SEMIO_UNIT_CACHE_JOBSERVER_FDS"])delete environment[name];
 return{...environment,...extra};
}

/** ⏱️ The longest a Cargo run of these tests may take before it is killed and named: far above a host at load 100 (a wrapped Cargo run took more than 150 s inside a cumulative land gate), far below a test budget, so a hang is a failure with a cause and never a silent wait. */
export const BOUNDED_RUN_MILLISECONDS_V1=420_000;

/** 🛠️ Runs Cargo offline when the registry cache has what the manifest needs and online otherwise; returns the finished process. A run past `BOUNDED_RUN_MILLISECONDS_V1` is killed with its process group and reported as `error.code === "ETIMEDOUT"`. */
export function cargoWithRegistryV1(cargo:string,args:readonly string[],options:Readonly<{cwd:string;env:NodeJS.ProcessEnv}>):ReturnType<typeof spawnSync>{
 const bounded={...options,encoding:"utf8" as const,maxBuffer:1<<26,timeout:BOUNDED_RUN_MILLISECONDS_V1,killSignal:"SIGKILL" as const};
 const offline=spawnSync(cargo,[...args,"--offline"],bounded);
 return offline.status===0?offline:spawnSync(cargo,[...args],bounded);
}

/** 🧯️ What a bounded run answered: `timedOut` names a run the bound ended, `descendants` the processes of its group that outlived it and were killed. */
export type BoundedRunV1=Readonly<{status:number|null;signal:NodeJS.Signals|null;stdout:string;stderr:string;timedOut:boolean;milliseconds:number;descendants:number}>;

/** ⏳️ Runs a command in its own process group and, past `milliseconds`, kills the whole group (descendants that hold the output pipes open included), so the answer arrives within the bound plus a small grace whatever the children do. */
export function boundedRunV1(command:string,args:readonly string[],options:Readonly<{cwd?:string;env?:NodeJS.ProcessEnv;milliseconds:number}>):Promise<BoundedRunV1>{
 return new Promise(done=>{
  const started=Date.now(),child=spawn(command,[...args],{cwd:options.cwd,env:options.env,detached:true,stdio:["ignore","pipe","pipe"]});let stdout="",stderr="",timedOut=false,answered=false,descendants=0;
  const group=()=>{try{process.kill(-child.pid!,0);return true;}catch{return false;}};
  const answer=(status:number|null,signal:NodeJS.Signals|null)=>{
   if(answered)return;answered=true;clearTimeout(timer);
   if(group()){descendants=1;try{process.kill(-child.pid!,"SIGKILL");}catch{}}
   done({status,signal,stdout,stderr,timedOut,milliseconds:Date.now()-started,descendants});
  };
  child.stdout!.on("data",chunk=>{stdout+=chunk;});child.stderr!.on("data",chunk=>{stderr+=chunk;});
  child.on("error",error=>{stderr+=String(error);answer(null,null);});
  child.on("exit",(status,signal)=>{setTimeout(()=>answer(status,signal),200);});
  const timer=setTimeout(()=>{timedOut=true;try{process.kill(-child.pid!,"SIGKILL");}catch{}setTimeout(()=>answer(null,"SIGKILL"),200);},options.milliseconds);
 });
}

/** 📝️ The failure text of a bounded run that did not end well, in both languages: which run, what ended it and the tail of what it said. */
export function boundedRunFailureV1(label:string,run:BoundedRunV1,milliseconds:number):string{
 const tail=run.stderr.split("\n").filter(Boolean).slice(-6).join("\n"),cause=run.timedOut?`did not finish within ${milliseconds} ms and was killed with its process group`:`ended with status ${run.status} signal ${run.signal}`;
 const ursache=run.timedOut?`endete nicht innerhalb von ${milliseconds} ms und wurde mit seiner Prozessgruppe beendet`:`endete mit Status ${run.status} Signal ${run.signal}`;
 return `${label} ${cause} / ${label} ${ursache}\n${tail}`;
}

/** 🧱️ Builds the probe once into `directory` and answers the executable. */
export function buildJobserverProbeV1(directory:string,cargo:string):string{
 mkdirSync(join(directory,"src"),{recursive:true});
 writeFileSync(join(directory,"Cargo.toml"),'[package]\nname = "jprobe"\nversion = "0.0.0"\nedition = "2021"\n[workspace]\n[dependencies]\njobserver = "0.1"\n');
 writeFileSync(join(directory,"src","main.rs"),MAIN);
 const run=cargoWithRegistryV1(cargo,["build"],{cwd:directory,env:plainCargoEnvironmentV1({CARGO_TARGET_DIR:join(directory,"t"),CARGO_INCREMENTAL:"0"})});
 const binary=join(directory,"t","debug","jprobe");
 if(run.status!==0||!existsSync(binary))throw Error("the jobserver probe did not build: "+String(run.stderr));
 return binary;
}

/** 📋️ What the probe printed. */
export type ProbeVerdictV1=Readonly<{variable:string|null;numJobs:string|null;pool:Readonly<{client:true;tokens:number}|{client:false;kind:string}>}>;
