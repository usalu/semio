import {noticeLanguagesV1} from "../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {writeDiagnosticLineV1,writeResultLineV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts";
import {meshArgumentsV1,meshCallRefusalV1,meshInputRefusalV1,meshInstalledV1,meshJsonLinesV1,meshLaunchV1,meshPlatformV1,meshProbeV1,meshReachRowsV1,meshRunV1,meshTextV1,meshWordTextV1,type MeshCommandLanguageV1,type MeshPlatformV1,type MeshProbeRowV1,type MeshReachRowV1,type MeshRunV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

/** 🎛️ What the command touches besides the mesh script: the runner, the platform, the output and the cancel signal; tests replace them. */
export type MeshCommandPortsV1=Readonly<{run?:MeshRunV1;platform?:string;signal?:AbortSignal;refuse?:(text:string)=>void;progress?:(text:string)=>void;stdin?:()=>Promise<string>}>;
const policy=schema.definitions.Policy.const;

/** ▶️ Runs `repo fleet mesh reach|call|probe` through the launch script of the mesh directory of this account (`mesh.sh` or `mesh.cmd`, picked from the mesh schema's `directory` policy): `reach` prints the reach matrix, `call <origin> <verb> [args...] [--input=<json>|--input=-]` runs one verb of the closed gate verb set on a peer and exits with its status (the request object of `listing`, `read` and `sweep-lost` travels as `--input`, or from the stdin of this command with `--input=-`; the verb and the input are validated against the mesh schema before anything is spawned), `probe` calls `ping` (else `status`) on every roster peer concurrently with progress and a verdict per peer. Exit 0 when it worked, 1 when a peer did not answer, 2 for a refusal (also a mesh that is not provisioned here), 130 when cancelled.
 * @see ../🧬️schema/🔣️.json */
export async function runFleetMeshCliV1(args:readonly string[],environment:NodeJS.ProcessEnv,write:(line:string)=>void=writeResultLineV1,ports:MeshCommandPortsV1={}):Promise<number>{
 const languages=noticeLanguagesV1(["en","de"] as const,environment,args),refuse=ports.refuse??writeDiagnosticLineV1,progress=ports.progress??writeDiagnosticLineV1;
 const say=(key:string,values:Readonly<Record<string,string|number>>={})=>languages.map(language=>meshTextV1(language,key,values)).join("\n");
 let parsed;try{parsed=meshArgumentsV1(args);}catch(error){refuse(say(error instanceof Error?error.message:"refuse.syntax"));return policy.exit.usage;}
 if(parsed.action==="call"){const refusal=meshCallRefusalV1(parsed.origin,parsed.verb,parsed.args);if(refusal!==undefined){refuse(say(refusal.key,refusal.values));return policy.exit.usage;}}
 let input=parsed.action==="call"?parsed.input:undefined;
 if(parsed.action==="call"){
  if(input==="-")try{input=await(ports.stdin??readStandardInput)();}catch{refuse(say("refuse.input",{verb:parsed.verb}));return policy.exit.usage;}
  const refusal=meshInputRefusalV1(parsed.verb,input);
  if(refusal!==undefined){refuse(say(refusal.key,refusal.values));return policy.exit.usage;}
 }
 const mesh=(ports.platform??meshPlatformV1()) as MeshPlatformV1,installed=meshInstalledV1(environment,mesh);
 if(!installed.provisioned){refuse(say("refuse.notProvisioned",{directory:installed.directory,script:installed.script}));return policy.exit.usage;}
 const controller=new AbortController(),abort=()=>controller.abort(),own=ports.signal;
 if(own?.aborted)abort();else own?.addEventListener("abort",abort,{once:true});
 if(own===undefined)for(const name of ["SIGINT","SIGTERM"] as const)process.once(name,abort);
 const run=ports.run??meshRunV1;
 const launch=(words:readonly string[],seconds:number,body?:string)=>{const command=meshLaunchV1(installed.directory,mesh,words,environment);return run(command.file,command.args,controller.signal,seconds*1000,body);};
 try{
  if(parsed.action==="call"){
   const outcome=await launch(["call",parsed.origin,parsed.verb,...parsed.args],(policy.verbTimeoutSeconds as Readonly<Record<string,number>>)[parsed.verb]??policy.callTimeoutSeconds,input);
   if(controller.signal.aborted)return policy.exit.cancelled;
   if(outcome.error!==undefined){refuse(say("refuse.spawn",{script:installed.script,error:outcome.error}));return policy.exit.usage;}
   const reply=meshJsonLinesV1(outcome.stdout)[0]??{ok:false,status:outcome.status,error:(outcome.stderr||outcome.stdout).trim()};
   const answer={...reply,target:parsed.origin};
   write(parsed.json?JSON.stringify(answer):JSON.stringify(answer,null,1));
   if(outcome.stderr!==""&&!parsed.json)progress(outcome.stderr.trimEnd());
   return outcome.status;
  }
  const reach=await launch(["reach"],policy.callTimeoutSeconds);
  if(reach.error!==undefined){refuse(say("refuse.spawn",{script:installed.script,error:reach.error}));return policy.exit.usage;}
  const rows=meshReachRowsV1(reach.stdout);
  if(reach.status!==0&&rows.length===0){refuse((reach.stderr||reach.stdout).trimEnd());return reach.status;}
  if(parsed.action==="reach"){
   if(parsed.json)write(JSON.stringify({version:1,rows}));
   else if(rows.length===0)for(const language of languages)write(meshTextV1(language,"reach.empty"));
   else for(const language of languages){write(meshTextV1(language,"reach.header",{count:rows.length}));for(const row of rows)write(reachLine(language,row));}
   return 0;
  }
  const total=rows.filter(row=>!(policy.probe.skipCauses as readonly string[]).includes(row.cause)).length;
  const result=await meshProbeV1(rows,(origin,verb)=>launch(["call",origin,verb],policy.probe.timeoutSeconds),controller.signal,(done,all)=>{for(const language of languages)progress(meshTextV1(language,"probe.progress",{done,total:all}));});
  const cancelled=controller.signal.aborted,ok=result.filter(row=>row.verdict==="ok").length,failed=result.some(row=>row.verdict==="failed"||row.verdict==="cancelled");
  if(parsed.json)write(JSON.stringify({version:1,ok,total,cancelled,peers:result}));
  else if(result.length===0)for(const language of languages)write(meshTextV1(language,"probe.empty"));
  else for(const language of languages){
   write(meshTextV1(language,cancelled?"probe.cancelled":"probe.header",{ok,done:result.filter(row=>row.verdict==="ok"||row.verdict==="failed").length,total}));
   for(const row of result)write(probeLine(language,row));
  }
  return cancelled?policy.exit.cancelled:failed?policy.exit.unreachable:0;
 }finally{
  own?.removeEventListener("abort",abort);
  if(own===undefined)for(const name of ["SIGINT","SIGTERM"] as const)process.removeListener(name,abort);
 }
}

/** 📥️ The whole standard input of this process as text. */
async function readStandardInput():Promise<string>{
 const chunks:Buffer[]=[];
 for await(const chunk of process.stdin)chunks.push(Buffer.from(chunk));
 return Buffer.concat(chunks).toString("utf8");
}

/** 🗺️ One line of the reach table in one language: origin, cause, fix and what they mean. */
export const reachLine=(language:MeshCommandLanguageV1,row:MeshReachRowV1):string=>`${row.originId.padEnd(12)}${row.cause.padEnd(20)}${row.fix.padEnd(15)}${meshWordTextV1(language,"cause",row.cause)}; ${meshWordTextV1(language,"fix",row.fix)}`;

/** 🩺️ One line of the probe table in one language: origin, verdict and the cause the reach matrix gives. */
export function probeLine(language:MeshCommandLanguageV1,row:MeshProbeRowV1):string{
 const verdict=row.verdict==="ok"?meshTextV1(language,"verdict.ok",{verb:row.verb??"",ms:row.ms??0}):row.verdict==="failed"?meshTextV1(language,"verdict.failed",{verb:row.verb??"",status:row.status??1}):row.verdict==="skipped"?meshTextV1(language,"verdict.skipped",{cause:meshWordTextV1(language,"cause",row.cause)}):meshTextV1(language,"verdict.cancelled");
 return `${row.originId.padEnd(12)}${verdict}`;
}
