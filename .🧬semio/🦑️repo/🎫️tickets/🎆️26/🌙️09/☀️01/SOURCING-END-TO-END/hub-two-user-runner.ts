import {spawn, type ChildProcessWithoutNullStreams} from "node:child_process";
import {mkdir,mkdtemp,readFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {createInterface} from "node:readline";
import {matchOwnerV1,verifyVerdictsV1} from "./hub-acceptance-contract.ts";
import {capacityForV1} from "./hub-two-user-capacity.ts";
import {readRetainedHubReadyReceiptV1} from "../../../../../../../🌎️hub/🚀️local-bootstrap/👷️dev-owner/🪪️ready/📋️data.ts";

const root=process.cwd(),ticket=import.meta.dir,origin="http://127.0.0.1:8789",serve="http://127.0.0.1:6084/";
const children=new Set<ChildProcessWithoutNullStreams>(),resident=new Set<Promise<never>>();
const env={...process.env};
for(const key of ["STEPS","JOURNEY","JOURNEY_ARTIFACTS","SOURCING_HUB_ONLY","SOURCING_HUB_SERVE_URL","SOURCING_RELAY_CONTROL","S_LOCAL_ONLY","S_LOCAL_RELAY_URL","S_LOCAL_RELAY_SECRET"])delete env[key];
let cancelled=false,stage="startup";
const stop=()=>{cancelled=true;for(const child of children)child.kill("SIGTERM");};
process.once("SIGINT",stop);process.once("SIGTERM",stop);

/** 🏃️ Enters each actual public Repo command under its own capacity admission. */
function start(role:Parameters<typeof capacityForV1>[0],label:string,args:string[],extra:NodeJS.ProcessEnv={},line?:(text:string)=>void){
 if(cancelled)throw Error("Acceptance cancelled");
 const budget=capacityForV1(role);
 const child=spawn("repo",["capacity","run",`--memory=${budget.megabytes}`,`--cpu=${budget.cpu}`,"--",...args],{cwd:root,env:{...env,...extra},stdio:["pipe","pipe","pipe"]});
 children.add(child);child.stdin.end();child.stderr.resume();
 const lines=createInterface({input:child.stdout,crlfDelay:Infinity});lines.on("line",text=>line?.(text));
 const done=new Promise<void>((ok,fail)=>{child.once("error",()=>fail(Error(label+" could not start")));child.once("close",(code,signal)=>{children.delete(child);lines.close();if(code===0&&signal===null)ok();else fail(Error(label+" failed or stopped"));});});
 void done.catch(()=>{});
 return {child,done};
}
function watch(label:string,done:Promise<void>){const ended=done.then(()=>{throw Error(label+" ended before acceptance completed");});void ended.catch(()=>{});resident.add(ended);return ended;}
async function held<T>(work:Promise<T>):Promise<T>{return Promise.race([work,...resident]);}
function deferred<T>(){let accept!:(value:T)=>void,reject!:(reason:Error)=>void;const promise=new Promise<T>((a,b)=>{accept=a;reject=b;});return {promise,accept,reject};}
function readRecord(text:string,prefix:string):unknown|undefined{const at=text.indexOf(prefix);if(at<0)return undefined;return JSON.parse(text.slice(at+prefix.length));}
async function checkHttp(url:string){const result=await fetch(url,{signal:AbortSignal.timeout(10000)});if(!result.ok)throw Error("Required local endpoint is unavailable");}
async function main(){
 if(process.argv.length!==2)throw Error("This runner accepts no filters or alternate owners");
 if(resolve(root)!==resolve(ticket,"../../../../../../.."))throw Error("Run from the checkout root");
 const generated=join(ticket,"🗑️generated");await mkdir(generated,{recursive:true});const attempt=await mkdtemp(join(generated,"hub-two-user-"));
 let session:unknown,ready:unknown;const readySignal=deferred<void>();let ownerSettled=false;
 stage="release Hub";const owner=start("owner","release Hub",["repo","dev","hub",origin,"--packages","stdio,stdio-text,gis,sourcing,space","--source-cut"],{SEMIO_BUILD_MODE:"release"},text=>{
  try{const a=readRecord(text,"[dev-local-hub] retained session "),b=readRecord(text,"[dev-local-hub] owned ready ");if(a!==undefined){if(session!==undefined)throw Error("duplicate session");session=a;}if(b!==undefined){if(ready!==undefined)throw Error("duplicate ready");ready=b;}if(session!==undefined&&ready!==undefined&&!ownerSettled){ownerSettled=true;if(!matchOwnerV1(session,ready))throw Error("owner mismatch");readySignal.accept();}}catch{readySignal.reject(Error("Invalid retained owner identity"));}
 });
 watch("release Hub",owner.done);await held(readySignal.promise);const receipt=readRetainedHubReadyReceiptV1(ready);if(receipt.origin!==origin)throw Error("Unexpected Hub origin");
 try{process.kill(receipt.pid,0);}catch{throw Error("Ready Hub process is no longer live");}
 await held(checkHttp(origin+"/healthz"));await held(checkHttp(origin+"/readyz"));
 console.log("Qualified retained release Hub; provisioning the two local harness users");
 stage="local user provisioning";const users=start("users","local user provisioning",["repo","tools","exec","--light","bun","--",join(ticket,"presence-live-users.ts"),join(attempt,"unused-owner-log")],{S_PRESENCE_HUB_DATA:receipt.dataRoot,S_OS_HUB_BIN:receipt.binaryPath});await held(users.done);
 stage="relay";const relaySignal=deferred<string>();const relay=start("relay","relay",["repo","tools","exec","--light","bun","--",join(ticket,"presence-live-relay.ts")],{S_RELAY_HUB:origin,S_RELAY_CONTROL:"8791"},text=>{const m=/^relay (.+) control 8791$/u.exec(text);if(m)try{const url=new URL(m[1]!);if(url.protocol==="http:"&&url.hostname==="127.0.0.1"&&url.port&&Number(url.port)<=65535&&url.pathname==="/"&&!url.search&&!url.hash&&!url.username&&!url.password)relaySignal.accept(url.origin);}catch{}});
 watch("relay",relay.done);const relayUrl=await held(relaySignal.promise);
 stage="Sourcing host";const serveSignal=deferred<void>();const host=start("serve","Sourcing host",["repo","tools","exec","--light","bun","--",join(ticket,"serve-sourcing-relay.ts")],{S_HUB_URL:relayUrl,S_RELAY_PORT:"6084"},text=>{if(text.includes("Sourcing relay dev host ready on "+serve))serveSignal.accept();});
 watch("Sourcing host",host.done);await held(serveSignal.promise);await held(checkHttp(serve));
 for(const language of ["en","de"]){
  stage="collaboration journey "+language;console.log("Running unfiltered two-user journey: "+language);
  const artifacts=join(attempt,language);await mkdir(artifacts);
  const journey=start("browser","collaboration journey "+language,["repo","tools","exec","--light","bun","--",join(ticket,"journey-collaboration.ts"),language],{JOURNEY:"collaboration",JOURNEY_ARTIFACTS:artifacts,SOURCING_HUB_ONLY:"1",SOURCING_HUB_SERVE_URL:serve,SOURCING_RELAY_CONTROL:"http://127.0.0.1:8791"});
  await held(journey.done);const verdicts=JSON.parse(await readFile(join(artifacts,"collaboration.json"),"utf8"));if(!verifyVerdictsV1(verdicts,language))throw Error("Incomplete or failed "+language+" Hub verdicts");
  console.log("Accepted all 13 Hub verdicts: "+language);
 }
 if(cancelled||[owner.child,relay.child,host.child].some(child=>child.exitCode!==null||child.signalCode!==null))throw Error("Owned acceptance process ended");
}
const progress=setInterval(()=>console.error("Two-user acceptance remains active"),30000);progress.unref();
try{await main();}catch{process.exitCode=1;console.error("Two-user acceptance failed at "+stage+"; a required owned stage or semantic verdict was unavailable.");}finally{clearInterval(progress);stop();await Promise.allSettled([...children].map(child=>new Promise<void>(done=>{if(child.exitCode!==null||child.signalCode!==null)done();else child.once("close",()=>done());})));process.removeListener("SIGINT",stop);process.removeListener("SIGTERM",stop);}
