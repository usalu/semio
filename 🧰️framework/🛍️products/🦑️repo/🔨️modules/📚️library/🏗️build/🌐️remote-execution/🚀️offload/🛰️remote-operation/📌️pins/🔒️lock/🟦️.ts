import{execFile}from"node:child_process";
import{createHash}from"node:crypto";
import{readFileSync}from"node:fs";
import{join}from"node:path";
import{REMOTE_OPERATION_POLICY_V1 as policy}from"../../📐️policy/🟦️.ts";
import{remoteClosureWorkspaceV1}from"../🧮️closure/🟦️.ts";

/** 🔒️ How the requester brought the workspace lock up to date: `none` (the operation does not ask for it), `current` (nothing to do), `refreshed` (path-only rows rewritten), `refused` (the lock cannot be made current; `detail` says why in both languages). */
export type RemoteWorkspaceLockV1=Readonly<{kind:"none"|"current"|"refreshed"}>|Readonly<{kind:"refused";detail:string}>;

/** 🔌️ Verifies or refreshes the lock of one workspace manifest of the checkout offline and says what it did; throws when the lock cannot be made current. */
export type RemoteLockEnsureV1=(input:Readonly<{root:string;manifest:string;environment:Readonly<Record<string,string|undefined>>;signal:AbortSignal}>)=>Promise<"current"|"refreshed">;

/** 🏃️ Runs one command to its end: the status (`null` when a signal ended it) and the tail of its error stream. Tests replace it. */
export type RemoteLockRunV1=(program:string,args:readonly string[],input:Readonly<{cwd:string;environment:Readonly<Record<string,string|undefined>>;signal:AbortSignal}>)=>Promise<Readonly<{status:number|null;stderr:string}>>;

const runLock:RemoteLockRunV1=(program,args,input)=>new Promise((done,fail)=>{
 execFile(program,[...args],{cwd:input.cwd,env:{...input.environment} as NodeJS.ProcessEnv,signal:input.signal,maxBuffer:1<<24,windowsHide:true},(error,_stdout,stderr)=>{
  if(error===null)return done({status:0,stderr});
  const code=(error as {code?:unknown}).code;
  if(typeof code==="number")return done({status:code,stderr});
  if(input.signal.aborted)return fail(input.signal.reason);
  done({status:null,stderr:stderr||error.message});
 });
});

/** 🔒️ The repository's own ensure step through its launcher: `repo cargo --store=shared -- metadata --no-deps --offline` reads no `--locked`, so the launcher's lock stage runs the minimal offline refresh and keeps the result only when no registry or git row moved (the path-only rule of `locked-arguments`), otherwise it restores the lock and refuses; the compiler probe of that Cargo runs through the launcher's enforcing store, never through the raw ingress. The outcome is read from the digest of `Cargo.lock` before and after.
 * @see ../../../../../../../../../🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧬️schema/🔣️.json */
export const remoteLockEnsureWithV1=(run:RemoteLockRunV1):RemoteLockEnsureV1=>async input=>{
 const manifest=join(input.root,input.manifest),lock=join(input.root,input.manifest,"..","Cargo.lock"),digest=():string|null=>{try{return createHash("sha256").update(readFileSync(lock)).digest("hex");}catch{return null;}},before=digest();
 const {status,stderr}=await run(input.environment.SEMIO_REPO_BINARY||"repo",["cargo","--store=shared","--configuration=prototype","--","metadata","--no-deps","--offline","--format-version=1","--manifest-path",manifest],{cwd:input.root,environment:{...input.environment,CARGO_NET_OFFLINE:"true"},signal:input.signal});
 if(status!==0)throw Error(`repo cargo metadata ${status===null?"was interrupted":`ended with status ${status}`}: ${stderr.trim().split("\n").filter(line=>line.trim()!=="").slice(-3).join(" | ")}`);
 return digest()===before?"current":"refreshed";
};

/** 🔒️ The default ensure step: {@link remoteLockEnsureWithV1} with real processes. */
export const remoteLockEnsureV1:RemoteLockEnsureV1=remoteLockEnsureWithV1(runLock);

/** 🔒️ Brings the `Cargo.lock` of the workspace a `cargo build` request names up to date with the live tree before the request is pinned: a path crate that appeared or moved since the lock was written would make every worker fail `--locked`. The rule is the path-only refresh (registry and git rows never move; if one would, the lock is restored and the request is refused). Operations without `pins.lock` and arguments without a checkout workspace are left alone; never throws except when `signal` aborts.
 * @see ../../🧬️schema/🔣️.json `Policy.pins.lock`
 * @see ../../../../../../../../../🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧬️schema/🔣️.json */
export async function remoteWorkspaceLockCurrentV1(root:string,operation:string,args:Readonly<Record<string,unknown>>,environment:Readonly<Record<string,string|undefined>>,signal:AbortSignal,ensure:RemoteLockEnsureV1=remoteLockEnsureV1):Promise<RemoteWorkspaceLockV1>{
 if(!(policy.pins.lock.operations as readonly string[]).includes(operation))return{kind:"none"};
 const workspace=remoteClosureWorkspaceV1(operation,args);
 if(workspace===undefined)return{kind:"none"};
 try{return{kind:await ensure({root,manifest:`${workspace}/${policy.pins.lock.manifest}`,environment,signal})};}
 catch(error){signal.throwIfAborted();const texts=(error as {texts?:Record<string,string>}).texts;return{kind:"refused",detail:`${workspace}: ${texts===undefined?String((error as Error)?.message??error):`${texts.en} | ${texts.de}`}`.slice(0,500)};}
}
