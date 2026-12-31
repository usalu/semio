import {cutCodePoints} from "../../../../../../../🚧️blockers/✂️text/🟦️.ts";
/** 🔌️ The real ports of the heal watcher: the observation of the fleet's green receipts against the contract files of the checkout, the flight record of the heal run on this machine, the check that the live tree is promotable, and the blocker report into the blockers of the worktree. The heal run itself is the installing stage of the readiness loop, never a process of the watcher.
 * @see ../🟦️.ts */
import {mkdirSync,readFileSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {hostname} from "node:os";
import {nativeReleaseOriginV1} from "../../../../../../../💻️client/🔌️mcp/📥️installation/🟦️.ts";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {machinePathV1} from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {storeGateV1} from "../../../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {greenReceiptsV1,greenSelectV1,greenTripleV1,greenVerifiedV1} from "../../../../../../⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🟦️.ts";
import {greenContractsV1} from "../../../../../../⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🟦️.ts";
import {greenAcceptedDigestsV1} from "../../../../../../⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🧾️witness/🟦️.ts";
import {greenRegistryVerifyV1} from "../../../../../../../💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts";
import {readFleetMachineV1} from "../../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {readSealedBlockedV1,sealedEntryOfV1,sealedPolicyV1,sealedTreeDriftV1} from "../../../../../🏛️sealed/🟦️.ts";
import {repositoryCommandKernelKeyV1,repositoryCommandKernelV1} from "../../../../../⌨️command/🧭️selection/🟦️.ts";
import {Blockers} from "../../../../../../../🚧️blockers/🟦️.ts";
import {GREEN_HEAL_POLICY_V1 as P,awaitGreenHealV1,createGreenHealV1,greenHealNeedSinceV1,greenHealDirectoryV1,greenHealSetV1,readGreenHealV1,type GreenHealAwaitResultV1,type GreenHealFlightV1,type GreenHealObservationV1,type GreenHealPortsV1} from "../🟦️.ts";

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

/** ✈️ The flight record of the heal run in `.cache/f/green-heal/flight.json` (schema `Flight`): written atomically when this host wins a claim, read by the next role of the host, removed when the claim ends; a record of another shape is no flight. */
export function greenHealFlightFileV1(file:string):GreenHealPortsV1["flight"]{
 const text=(value:unknown):value is string=>typeof value==="string"&&value!=="",whole=(value:unknown):value is number=>Number.isSafeInteger(value)&&(value as number)>=0;
 return Object.freeze<GreenHealPortsV1["flight"]>({
  read(){try{const row=JSON.parse(readFileSync(file,"utf8")) as Partial<GreenHealFlightV1>;return row.version===1&&whole(row.number)&&row.number>=1&&text(row.origin)&&text(row.set)&&text(row.triple)&&text(row.directory)&&whole(row.claimedMs)?{version:1,number:row.number,origin:row.origin,set:row.set,triple:row.triple,directory:row.directory,claimedMs:row.claimedMs}:undefined;}catch{return undefined;}},
  write(flight){mkdirSync(dirname(file),{recursive:true});const temporary=`${file}.${process.pid}.tmp`;try{writeFileSync(temporary,JSON.stringify(flight));renameSync(temporary,file);}finally{rmSync(temporary,{force:true});}},
  clear(){rmSync(file,{force:true});},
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

/** 🏭️ The watcher of a running readiness role: `ready` whether the host is healthy enough to start the heal now (the readiness record, no stage in flight, no memory shedding). The readiness loop runs the heal (`claim`, `line`, `ended` of the watcher); its blocker reports go to the worktree's blockers. */
export function createRealGreenHealV1(input:Readonly<{root:string;environment:Readonly<Record<string,string|undefined>>;origin?:string;say(line:string):void;signal:AbortSignal;tree():string|null|Promise<string|null>;ready():Readonly<{ok:boolean;reason?:string}>}>):ReturnType<typeof createGreenHealV1>{
 const origin=input.origin??input.environment.SEMIO_FLEET_ORIGIN??readFleetMachineV1(input.root)?.originId??hostname(),store=input.environment.SEMIO_FLEET_STORE_ROOT;
 const ports:GreenHealPortsV1={
  origin,signal:input.signal,now:Date.now,tree:input.tree,say:input.say,
  needSince:contracts=>greenHealNeedSinceV1({nowMs:Date.now(),modifiedMs:Object.keys(contracts).flatMap(path=>{try{return[statSync(join(input.root,...path.split("/"))).mtimeMs];}catch{return[];}})}),
  store:()=>store!==undefined&&store!==""&&storeGateV1.open(store)?store:undefined,
  observe:createGreenHealObserverV1({root:input.root,environment:input.environment}),
  eligible:()=>{const machine=readFleetMachineV1(input.root);if(!nativeReleaseOriginV1(machine))return{ok:false,reason:"a worker takes the CLI releases of its group server and never heals / ein Arbeiter übernimmt die CLI-Freigaben seines Gruppenservers und heilt nie"};const ready=input.ready();if(!ready.ok)return ready;const tree=greenHealPromotableV1(input.root,input.environment);return tree.ok?{ok:true}:{ok:false,reason:tree.reason??"promotion"};},
  flight:greenHealFlightFileV1(machinePathV1(input.root,...P.localDirectory,P.flightName)),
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
