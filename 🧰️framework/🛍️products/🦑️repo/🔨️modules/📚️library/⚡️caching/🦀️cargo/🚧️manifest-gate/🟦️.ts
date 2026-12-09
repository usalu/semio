import {createHash} from "node:crypto";
import {mkdirSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join,resolve,sep} from "node:path";
import {machinePathV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {runToolSyncV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {errorTextsV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
import {manifestClosureV1} from "../🧮️manifest-closure/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Policy.const;
const sha256=(value:string|Uint8Array)=>createHash("sha256").update(value).digest("hex");
const render=(row:string,values:Record<string,string|number>)=>row.replace(/\{(\w+)\}/gu,(_all,name:string)=>String(values[name]));
const fill=(text:{en:string;de:string},values:Record<string,string|number>)=>[text.en,text.de].map(row=>render(row,values)).join(" | ");

/** 🚫️ The typed refusal of an unreadable Cargo manifest: a boundary renders `texts` in the chosen language and exits non-zero.
 * @see ../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📣️progress/🧬️schema/🔣️.json TypedRefusals */
export class CargoManifestRefusedV1 extends Error{
 readonly texts:Readonly<{en:string;de:string}>;
 constructor(texts:Readonly<{en:string;de:string}>){super(texts.en);this.name="CargoManifestRefused";this.texts=texts;}
}
const posix=(path:string)=>path.split(sep).join("/");

/** 🔌️ The one way the gate asks Cargo: arguments, working directory and cancellation in, exit status and diagnostics out. */
export type CargoManifestPortV1=(args:readonly string[],cwd:string,signal?:AbortSignal)=>Promise<Readonly<{status:number|null;stderr:string}>>;
/** 🚧️ The verdict of one gate run: `unchanged` when the stamp matched and Cargo was not asked, `skipped` when the command has no Cargo work. */
export type CargoManifestGateOutcomeV1=Readonly<{state:"skipped"|"unchanged"|"passed"|"failed";attempts:number;manifest?:string;message?:string;text?:string;texts?:Readonly<{en:string;de:string}>}>;
/** 🎛️ Everything the gate reads: the repository root, the invocation arguments, an optional Cargo port, sleep (settle pause) and progress sink. */
export type CargoManifestGateOptionsV1=Readonly<{root:string;args:readonly string[];environment?:NodeJS.ProcessEnv;signal?:AbortSignal;write?:(line:string)=>void;port?:CargoManifestPortV1;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;stateRoot?:string}>;

/** 🔨️ The default port: Cargo through the tool registry, output captured, never inherited. It never loads a script provider, so the gate runs inside every command closure, including the minimal pinned one that carries no provider module. */
export const repositoryCargoManifestPortV1=(environment:NodeJS.ProcessEnv=process.env):CargoManifestPortV1=>async(args,cwd,signal)=>{
 signal?.throwIfAborted();
 const result=runToolSyncV1("cargo",[...args],{cwd,env:environment,encoding:"utf8",timeout:policy.budgetMilliseconds,killSignal:"SIGKILL"});
 if(result.error)throw result.error;
 return {status:result.status,stderr:result.stderr};
};

const settle=(milliseconds:number,signal?:AbortSignal)=>new Promise<void>((done,fail)=>{
 const timer=setTimeout(()=>{signal?.removeEventListener("abort",abort);done();},milliseconds),abort=()=>{clearTimeout(timer);fail(signal!.reason);};
 if(signal?.aborted)abort();else signal?.addEventListener("abort",abort,{once:true});
});

type Snapshot=Readonly<{key:string;workspaces:readonly string[]}>|undefined;

/** 🔑️ The digest key of every manifest the root workspace closure reads, with the manifests that declare a workspace; `undefined` when the closure cannot be derived from manifests alone (Cargo stays the authority then and nothing is stamped). */
function snapshotV1(root:string):Snapshot{
 try{
  const closure=manifestClosureV1(root,["."],{scope:"workspace",tests:true}),workspaces=closure.inputs.filter(row=>row.digest!==null&&!row.path.startsWith("ls:")&&row.path.endsWith("Cargo.toml")&&/^\[workspace\]/mu.test(readFileSync(resolve(root,row.path),"utf8"))).map(row=>posix(row.path)).slice(0,policy.maximumWorkspaces);
  return Object.freeze({key:sha256(JSON.stringify([policy.version,closure.inputs])),workspaces:Object.freeze(workspaces.length?workspaces:["Cargo.toml"])});
 }catch{return undefined;}
}

const stampFile=(root:string,stateRoot?:string)=>join(stateRoot??machinePathV1(root,".cache",...policy.stateDirectory),sha256(resolve(root)).slice(0,32)+".json");
function recallV1(file:string,root:string,key:string):boolean{
 try{const stamp=JSON.parse(readFileSync(file,"utf8"));return validateJsonSchemaSubset(schema.definitions.Stamp,stamp,schema).length===0&&stamp.key===key&&stamp.workspace===resolve(root);}catch{return false;}
}
function rememberV1(file:string,root:string,key:string):void{
 const temporary=file+"."+process.pid+".tmp";
 try{mkdirSync(dirname(file),{recursive:true});writeFileSync(temporary,JSON.stringify({version:1,workspace:resolve(root),key}));renameSync(temporary,file);}catch{try{rmSync(temporary,{force:true});}catch{}}
}

/** 🧭️ The manifest a Cargo diagnostic names (`failed to parse manifest at `<path>``), repository-relative, else the workspace manifest that was checked. */
function offenderV1(root:string,stderr:string,fallback:string):string{
 const named=/manifest at `([^`]+)`/u.exec(stderr)?.[1]??/(?:^|\s)(\/[^\s`:]*Cargo\.toml|[A-Za-z]:[\\/][^\s`:]*Cargo\.toml)/u.exec(stderr)?.[1];
 if(named===undefined)return fallback;
 const base=resolve(root)+sep,full=resolve(named);return posix(full.startsWith(base)?full.slice(base.length):named);
}

/** 🔬️ One pass: `cargo metadata --no-deps --offline` over every workspace manifest, the first refusal named by manifest and Cargo message. */
async function checkV1(options:CargoManifestGateOptionsV1,workspaces:readonly string[],port:CargoManifestPortV1):Promise<Readonly<{manifest:string;message:string;unavailable?:true}>|undefined>{
 for(const workspace of workspaces){
  let result:Awaited<ReturnType<CargoManifestPortV1>>;
  try{result=await port([...policy.cargo,"--manifest-path",resolve(options.root,workspace)],options.root,options.signal);}
  catch(error){if(options.signal?.aborted)throw error;return {manifest:workspace,message:errorTextsV1(error).slice(0,policy.maximumMessageCharacters),unavailable:true};}
  if(result.status!==0){const message=result.stderr.trim().slice(0,policy.maximumMessageCharacters);return {manifest:offenderV1(options.root,result.stderr,workspace),message:message||"exit status "+String(result.status)};}
 }
 return undefined;
}

/** 🚧️ Validates the workspace Cargo manifests in seconds before the project graph is read (the graph read can take minutes; a manifest error then surfaced only afterwards).
 * Runs `cargo metadata --no-deps --offline` through the port, re-checks only when a manifest digest changed since the last passing check (stamp in the machine state of the original checkout), and on a failure re-checks once after the settle pause so a peer's transient edit does not refuse the run.
 * Cancellation rejects with the signal's reason. A failure carries a bilingual text naming the offending manifest and Cargo's message.
 * @see https://doc.rust-lang.org/cargo/commands/cargo-metadata.html
 * @see ./🧬️schema/🔣️.json */
export async function cargoManifestGateV1(options:CargoManifestGateOptionsV1):Promise<CargoManifestGateOutcomeV1>{
 const {root,args,signal}=options,environment=options.environment??process.env,write=options.write??(()=>undefined);
 if(!policy.commands.includes(args[0]??""))return {state:"skipped",attempts:0};
 const first=snapshotV1(root);
 if(first===undefined&&!readFileOrUndefined(join(root,"Cargo.toml")))return {state:"skipped",attempts:0};
 const file=stampFile(root,options.stateRoot),port=options.port??repositoryCargoManifestPortV1(environment),pause=options.sleep??settle;
 if(first!==undefined&&recallV1(file,root,first.key)){write(fill(policy.texts.unchanged,{}));return {state:"unchanged",attempts:0};}
 write(fill(policy.texts.checking,{}));
 let current=first,failure:Awaited<ReturnType<typeof checkV1>>;
 for(let attempt=1;attempt<=policy.attempts;attempt++){
  signal?.throwIfAborted();
  failure=await checkV1(options,current?.workspaces??["Cargo.toml"],port);
  if(failure===undefined){if(current!==undefined)rememberV1(file,root,current.key);write(fill(policy.texts.passed,{}));return {state:"passed",attempts:attempt};}
  if(attempt<policy.attempts){write(fill(policy.texts.settling,{seconds:policy.settleMilliseconds/1000,manifest:failure.manifest,message:failure.message}));await pause(policy.settleMilliseconds,signal);current=snapshotV1(root)??current;}
  else{
   const row=failure.unavailable?policy.texts.unavailable:policy.texts.failed,values={manifest:failure.manifest,message:failure.message},text=fill(row,values);
   return {state:"failed",attempts:attempt,manifest:failure.manifest,message:failure.message,text,texts:Object.freeze({en:render(row.en,values),de:render(row.de,values)})};
  }
 }
 throw Error("unreachable");
}

function readFileOrUndefined(path:string):string|undefined{try{return readFileSync(path,"utf8");}catch{return undefined;}}
