import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync} from "node:fs";
import {constants} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {proveRemoteExecutionSandboxV1,REMOTE_EXECUTION_SANDBOX_PROBE_V1,type RemoteExecutionSandboxProofV1} from "../../../../🔒️sandbox/🟦️.ts";
import {CHECKOUT_FENCE_POLICY_V1 as shared,checkoutFenceEnvironmentV1,checkoutFenceJudgeV1,checkoutFenceLinesV1,checkoutFenceProfileV1,checkoutFenceRealV1,checkoutFenceRulesV1,checkoutTestFenceEntryV1,type CheckoutFenceRealV1,type CheckoutFenceRulesV1} from "../../../🔬️checkout-test/🚧️fence/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🚧️ What the fence of a carried test adds to the checkout test fence.
 * @see ./🧬️schema/🔣️.json */
export const CARRIED_FENCE_POLICY_V1=schema.definitions.Policy.const;
const P=CARRIED_FENCE_POLICY_V1;

/** 🗺️ The folders of one job: the checkout and state folder of the worker, the home of its account and the temporary folder of the run. */
export type CarriedFenceFoldersV1=Readonly<{checkout:string;state:string;home:string;temporary:string}>;
/** 🪡️ The seams of the fence: a test injects the host, the probe and where the temporary folder lies. */
export type CarriedFencePortsV1=Readonly<{platform?:string;prove?:RemoteExecutionSandboxProofV1;temporaryParent?:string;real?:CheckoutFenceRealV1;runtime?:string;signal?:AbortSignal}>;

/** 💬️ One text of the carried fence in both languages, `<en> / <de>`. */
export const carriedFenceTextV1=(key:keyof typeof schema.texts,detail:string=""):string=>(["en","de"] as const).map(language=>schema.texts[key][language].replace("{detail}",()=>detail.slice(0,200))).join(" / ");

/** 🧽️ The scratch folders of the lane's build directory that Cargo compiles into integration tests and benchmarks as `CARGO_TARGET_TMPDIR`, only for a program that lies in that build directory.
 * @see https://doc.rust-lang.org/cargo/reference/environment-variables.html */
export function carriedFenceScratchV1(environment:Readonly<Record<string,string|undefined>>,program:string,real:CheckoutFenceRealV1=checkoutFenceRealV1):readonly string[]{
 const named=P.scratch.directories.map(name=>environment[name]).find(value=>value!==undefined&&value!=="");
 if(named===undefined)return [];
 const build=real(named),path=real(program);
 return path.startsWith(build+"/")?[`${build}/${P.scratch.folder}`,`${build}/${path.slice(build.length+1).split("/")[0]}/${P.scratch.folder}`]:[];
}

/** 📐️ The rules of the checkout test fence for a test program of a carried source: it may write the temporary folder of the run and the scratch folders Cargo gave it, nothing else. */
export function carriedFenceRulesV1(folders:CarriedFenceFoldersV1,real:CheckoutFenceRealV1=checkoutFenceRealV1,scratch:readonly string[]=[]):CheckoutFenceRulesV1{
 const rules=checkoutFenceRulesV1({kind:"file",checkout:folders.checkout,state:folders.state,home:folders.home,capacity:folders.temporary,temporary:folders.temporary,changed:[]},real);
 return Object.freeze({...rules,writable:[real(folders.temporary),...scratch]});
}

/** 📜️ The profile of the checkout test fence with the further refusals of a carried test; a later rule of a profile wins over an earlier one. */
export const carriedFenceProfileV1=(rules:CheckoutFenceRulesV1):string=>[checkoutFenceProfileV1(rules),...P.profile].join("\n");

/** 🌱️ The environment of a test program: that of a fenced checkout test, what Cargo tells a test, and an empty Git configuration. Pure. */
export function carriedFenceEnvironmentV1(environment:Readonly<Record<string,string|undefined>>,temporary:string):Record<string,string>{
 const rule=P.environment,cargo=(name:string):boolean=>(rule.names.includes(name)||rule.prefixes.some(prefix=>name.startsWith(prefix)))&&!shared.environment.banned.some(word=>name.toLowerCase().includes(word));
 return{...Object.fromEntries(Object.entries(environment).filter((row):row is [string,string]=>row[1]!==undefined&&cargo(row[0]))),...checkoutFenceEnvironmentV1(environment,temporary),...rule.set};
}

/** 🚫️ Why this machine cannot set the fence with this profile, in words; `undefined` when it can. */
export async function carriedFenceRefusalV1(input:Readonly<{profile:string;platform?:string;prove?:RemoteExecutionSandboxProofV1;signal?:AbortSignal}>):Promise<string|undefined>{
 const platform=input.platform??process.platform;
 if(platform!=="darwin")return carriedFenceTextV1("platform",platform);
 const answer=await (input.prove??proveRemoteExecutionSandboxV1)([shared.launcher,"-p",input.profile,"/usr/bin/true"],REMOTE_EXECUTION_SANDBOX_PROBE_V1.timeoutMilliseconds,input.signal);
 return answer.kind==="confines"?undefined:carriedFenceTextV1("probe",answer.detail);
}

/** 🚪️ The fence of one job: the runner words Cargo starts every test program with, what the fence did to the run that ended, and the removal of its temporary folder. Refuses with its reason where the fence cannot be set.
 * @see ./🧪️tests/🚧️profile/🟦️.ts */
export async function openCarriedFenceV1(input:Omit<CarriedFenceFoldersV1,"temporary">&Readonly<{cwd:()=>string}>,ports:CarriedFencePortsV1={}){
 const real=ports.real??checkoutFenceRealV1,temporary=real(mkdtempSync(join(ports.temporaryParent??shared.temporaryParent,"semio-fence-"))),folders={checkout:input.checkout,state:input.state,home:input.home,temporary},dispose=():void=>rmSync(temporary,{recursive:true,force:true});
 try{
  const rules=carriedFenceRulesV1(folders,real),unable=await carriedFenceRefusalV1({profile:carriedFenceProfileV1(rules),...ports});
  if(unable!==undefined){dispose();return{kind:"refuse" as const,message:unable};}
  return{
   kind:"fenced" as const,temporary,dispose,
   runner:[ports.runtime??process.execPath,...P.runtimeFlags,fileURLToPath(import.meta.url),folders.checkout,folders.state,folders.home,temporary] as const,
   judge(streams:Readonly<{exitCode:number;stdout:string;stderr:string}>){
    const fence=checkoutFenceJudgeV1({...streams,cwd:input.cwd(),rules},real);
    return{lines:(["en","de"] as const).map(language=>`[fence] ${schema.texts.fenced[language]}\n`).join("")+checkoutFenceLinesV1(fence),auxiliary:[checkoutTestFenceEntryV1(fence)]};
   },
  };
 }catch(error){dispose();return{kind:"refuse" as const,message:carriedFenceTextV1("probe",String((error as Error)?.message??error))};}
}

/** 🏃️ The target runner: `<checkout> <state> <home> <temporary> <program> [arguments]`. Starts the program inside the fence or not at all and gives its status. All output of the program goes to standard error, the stream a requester receives while the job runs, so a job that is cancelled or runs out of time keeps the results it had. */
export async function runCarriedFenceV1(words:readonly string[],ports:CarriedFencePortsV1&Readonly<{environment?:Readonly<Record<string,string|undefined>>;say?:(line:string)=>void}>={}):Promise<number>{
 const say=ports.say??((line:string)=>{process.stderr.write(line);}),refuse=(detail:string):number=>{say(`[fence] ${carriedFenceTextV1("refused",detail)}\n`);return P.refusedStatus;};
 try{
  const [checkout,state,home,temporary,...program]=words;
  if(program.length===0)return refuse("no program / kein Programm");
  const environment=ports.environment??process.env,rules=carriedFenceRulesV1({checkout:checkout!,state:state!,home:home!,temporary:temporary!},ports.real,carriedFenceScratchV1(environment,program[0]!,ports.real)),profile=carriedFenceProfileV1(rules),unable=await carriedFenceRefusalV1({profile,...ports});
  if(unable!==undefined)return refuse(unable);
  const env=carriedFenceEnvironmentV1(environment,rules.writable[0]!),loader=env[P.loader.variable];
  const child=spawnSync(shared.launcher,["-p",profile,...loader===undefined?[]:[P.loader.setter,`${P.loader.variable}=${loader}`],...program],{stdio:["inherit",2,"inherit"],env});
  if(child.error)return refuse(child.error.message);
  return child.status??128+(constants.signals[child.signal!]??0);
 }catch(error){return refuse(String((error as Error)?.message??error));}
}

if(import.meta.main)process.exit(await runCarriedFenceV1(process.argv.slice(2),{environment:process.env}));
