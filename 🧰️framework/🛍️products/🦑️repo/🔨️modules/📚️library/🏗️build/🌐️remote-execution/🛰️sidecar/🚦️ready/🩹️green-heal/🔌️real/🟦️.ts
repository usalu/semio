import {cutCodePoints} from "../../../../../../../🚧️blockers/✂️text/🟦️.ts";
/** 🔌️ The real ports of the heal watcher: the observation of the fleet's green receipts against the contract files of the checkout, the heal install as a child process with line streaming, a time bound and graceful cancellation of its whole process tree, the check that the live tree is promotable, and the blocker report into the blockers of the worktree.
 * @see ../🟦️.ts */
import {spawn} from "node:child_process";
import {appendFileSync,mkdirSync,rmSync,statSync} from "node:fs";
import {hostname} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {StringDecoder} from "node:string_decoder";
import {machinePathV1} from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {terminateOwnedProcessTreeGracefullyV1} from "../../../../../../../../../../🔨️modules/🏃️process/🪓️termination/🟦️.ts";
import {storeGateV1} from "../../../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {greenReceiptsV1,greenSelectV1,greenTripleV1,greenVerifiedV1} from "../../../../../../⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🟦️.ts";
import {greenContractsV1} from "../../../../../../⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🟦️.ts";
import {greenAcceptedDigestsV1} from "../../../../../../⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🧾️witness/🟦️.ts";
import {greenRegistryVerifyV1} from "../../../../../../../💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts";
import {readFleetMachineV1} from "../../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {readSealedBlockedV1,sealedEntryOfV1,sealedPolicyV1,sealedTreeDriftV1} from "../../../../../🏛️sealed/🟦️.ts";
import {repositoryCommandKernelKeyV1,repositoryCommandKernelV1} from "../../../../../⌨️command/🧭️selection/🟦️.ts";
import {Blockers} from "../../../../../../../🚧️blockers/🟦️.ts";
import {GREEN_HEAL_POLICY_V1 as P,awaitGreenHealV1,createGreenHealV1,greenHealNeedSinceV1,greenHealDirectoryV1,greenHealSetV1,readGreenHealV1,type GreenHealAwaitResultV1,type GreenHealBuildV1,type GreenHealObservationV1,type GreenHealPortsV1} from "../🟦️.ts";

/** 👀️ Compares the contract files of the checkout `root` with the verified receipts of the fleet store: `fleet` is false for a machine of no fleet class or without store or contracts, `compatible` whether the selection rule finds a receipt that fits. The signatures of a set of receipts are verified once. */
export function createGreenHealObserverV1(input:Readonly<{root:string;environment:Readonly<Record<string,string|undefined>>;gate?:Pick<typeof storeGateV1,"open">;verify?:Parameters<typeof greenVerifiedV1>[0];nowMs?:()=>number}>):()=>Promise<GreenHealObservationV1>{
 let covered="",verified:ReadonlySet<string>=new Set();
 const store=input.environment.SEMIO_FLEET_STORE_ROOT,gate=input.gate??storeGateV1;
 return async()=>{
  const triple=greenTripleV1(),contracts=greenContractsV1(input.root);
  if(triple===undefined||store===undefined||store===""||!gate.open(store)||contracts===undefined)return{fleet:false,compatible:false};
  const receipts=greenReceiptsV1(store,triple),key=receipts.map(row=>row.signature.value).join("|");
  if(key!==covered){verified=await greenVerifiedV1(input.verify??greenRegistryVerifyV1({root:input.root,storeRoot:store,environment:input.environment}),receipts);covered=key;}
  const decision=greenSelectV1({receipts,verified,triple,need:{contracts,accepts:greenAcceptedDigestsV1({root:input.root,storeRoot:store,triple,receipts,need:contracts})},nowMs:(input.nowMs??Date.now)()});
  return{fleet:true,compatible:decision.action!=="build",triple,contracts};
 };
}

/** 🛠️ Runs `command` as a child process of its own group in `cwd`, streams its lines to `onLine` and to the log file, and stops its whole tree gracefully when `signal` aborts or `timeoutMilliseconds` pass. `code` is null for a stopped or unstartable child.
 * @see ../🧪️tests/🟦️.ts */
export function runGreenHealBuildV1(input:Readonly<{command:string;args:readonly string[];env:Readonly<Record<string,string|undefined>>;cwd:string;log?:string;signal:AbortSignal;timeoutMilliseconds:number;onLine(line:string):void}>):Promise<GreenHealBuildV1>{
 return new Promise(done=>{
  const lines:string[]=[];
  let child:ReturnType<typeof spawn>;
  if(input.log!==undefined){try{mkdirSync(dirname(input.log),{recursive:true});rmSync(input.log,{force:true});}catch{}}
  try{child=spawn(input.command,[...input.args],{cwd:input.cwd,env:input.env as NodeJS.ProcessEnv,stdio:["ignore","pipe","pipe"],detached:process.platform!=="win32",windowsHide:true});}
  catch(error){done({code:null,lines:[String((error as Error).message)],timedOut:false,spawnFailed:true});return;}
  let timedOut=false,ended=false;
  const stop=():void=>{if(!ended&&child.pid!==undefined)void terminateOwnedProcessTreeGracefullyV1(child.pid);};
  const timer=setTimeout(()=>{timedOut=true;stop();},input.timeoutMilliseconds);
  timer.unref?.();
  input.signal.addEventListener("abort",stop,{once:true});
  if(input.signal.aborted)stop();
  const take=(text:string):void=>{for(const row of text.split(/\r?\n/u)){if(row==="")continue;lines.push(row);if(lines.length>P.tailLines)lines.shift();if(input.log!==undefined)try{appendFileSync(input.log,row+"\n");}catch{}try{input.onLine(row);}catch{}}};
  for(const stream of[child.stdout,child.stderr]){if(stream===null)continue;const decoder=new StringDecoder("utf8");let rest="";stream.on("data",(chunk:Buffer)=>{const text=rest+decoder.write(chunk),cut=text.lastIndexOf("\n");if(cut<0){rest=text;return;}take(text.slice(0,cut));rest=text.slice(cut+1);});stream.on("end",()=>{take(rest+decoder.end());rest="";});}
  const finish=(code:number|null,spawnFailed=false):void=>{if(ended)return;ended=true;clearTimeout(timer);input.signal.removeEventListener("abort",stop);done({code,lines,timedOut,...spawnFailed?{spawnFailed:true}:{}});};
  child.on("error",error=>{lines.push(String(error.message));finish(null,true);});
  child.on("close",code=>finish(code));
 });
}

/** 🌳️ Whether the live tree can be promoted for the heal install: no entry of the front door and of the install's kernel holds a refusal that still describes the live tree. A refusal that describes an older tree, a transient one or none lets the install ask the promoter itself. */
export function greenHealPromotableV1(root:string,environment:Readonly<Record<string,string|undefined>>=process.env,nowMs:number=Date.now()):Readonly<{ok:boolean;reason?:string}>{
 try{
  const door=repositoryCommandKernelKeyV1(fileURLToPath(new URL("../../../../../🏛️sealed/🚪️entry/🟦️.ts",import.meta.url))),kernel=repositoryCommandKernelV1(["run","repo-mcp:install"],environment).entry;
  for(const entry of new Set([door,kernel])){
   const blocked=readSealedBlockedV1(sealedEntryOfV1(root,entry));
   if(blocked===undefined||blocked.transient)continue;
   const holds=blocked.tree!==null?sealedTreeDriftV1(root,blocked.tree).fresh:nowMs-blocked.atMs<sealedPolicyV1.blockedRetryMilliseconds;
   if(holds){const first=blocked.rows[0];return{ok:false,reason:first===undefined?entry:cutCodePoints(`${first.path}:${first.line}:${first.column} ${first.message}`,P.maximumCauseCharacters)};}
  }
 }catch{}
 return{ok:true};
}

/** 🏭️ The watcher of a running readiness role: `command` yields the heal install's command line (the installing stage of the readiness plan) or `undefined` without a repo binary, `ready` whether the host is healthy enough to build now (the readiness record, no stage in flight, no memory shedding). The install runs with the source `heal`; its blocker reports go to the worktree's blockers. */
export function createRealGreenHealV1(input:Readonly<{root:string;environment:Readonly<Record<string,string|undefined>>;origin?:string;say(line:string):void;signal:AbortSignal;tree():string|null|Promise<string|null>;ready():Readonly<{ok:boolean;reason?:string}>;command():Readonly<{command:string;args:readonly string[];env:Readonly<Record<string,string|undefined>>}>|undefined;home?:string}>):ReturnType<typeof createGreenHealV1>{
 const origin=input.origin??input.environment.SEMIO_FLEET_ORIGIN??readFleetMachineV1(input.root)?.originId??hostname(),store=input.environment.SEMIO_FLEET_STORE_ROOT,log=machinePathV1(input.root,...P.logDirectory,P.logName);
 const ports:GreenHealPortsV1={
  origin,signal:input.signal,now:Date.now,tree:input.tree,say:input.say,
  needSince:contracts=>greenHealNeedSinceV1({nowMs:Date.now(),modifiedMs:Object.keys(contracts).flatMap(path=>{try{return[statSync(join(input.root,...path.split("/"))).mtimeMs];}catch{return[];}})}),
  store:()=>store!==undefined&&store!==""&&storeGateV1.open(store)?store:undefined,
  observe:createGreenHealObserverV1({root:input.root,environment:input.environment}),
  eligible:()=>{const ready=input.ready();if(!ready.ok)return ready;const tree=greenHealPromotableV1(input.root,input.environment);return tree.ok?{ok:true}:{ok:false,reason:tree.reason??"promotion"};},
  build:request=>{
   const launch=input.command();
   if(launch===undefined)return Promise.resolve({code:null,lines:[],timedOut:false,spawnFailed:true});
   return runGreenHealBuildV1({command:launch.command,args:launch.args,env:{...launch.env,SEMIO_REPO_INSTALL_SOURCE:P.source},cwd:input.root,log,signal:request.signal,timeoutMilliseconds:request.timeoutMilliseconds,onLine:request.onLine});
  },
  report:request=>new Blockers(input.root,origin).report({...request,evidence:[...request.evidence]}),
 };
 return createGreenHealV1(ports);
}

/** 🛋️ The wait of an install that found no fitting green receipt (source `green` or `adopt`) for the heal of its contract set: reads the claims of the fleet store, polls with a real clock and says its progress through `say`. Nothing to wait for (no fleet class, store or contracts, `SEMIO_GREEN_HEAL=off`) answers `none` at once, so such an install builds as before.
 * @see ../🟦️.ts `awaitGreenHealV1` */
export function awaitGreenHealInstallV1<A extends Readonly<{state:string}>>(input:Readonly<{root:string;storeRoot:string|undefined;source:string;environment?:Readonly<Record<string,string|undefined>>;origin?:string;adopt():Promise<A>;check():void;say(line:string):void;now?():number;sleep?(milliseconds:number):Promise<void>}>):Promise<GreenHealAwaitResultV1<A>>{
 const environment=input.environment??process.env,triple=greenTripleV1(),contracts=greenContractsV1(input.root);
 if(environment.SEMIO_GREEN_HEAL==="off"||triple===undefined||contracts===undefined||input.storeRoot===undefined||input.storeRoot==="")return Promise.resolve({adoption:undefined,reason:"none"});
 const set=greenHealSetV1(contracts),directory=greenHealDirectoryV1(input.storeRoot,triple,set),now=input.now??Date.now;
 return awaitGreenHealV1({origin:input.origin??environment.SEMIO_FLEET_ORIGIN??readFleetMachineV1(input.root)?.originId??hostname(),source:input.source,set,now,sleep:input.sleep??(milliseconds=>new Promise(done=>{setTimeout(done,milliseconds);})),records:()=>readGreenHealV1(directory,now()),adopt:input.adopt,say:input.say,check:input.check});
}
