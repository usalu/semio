import{probeStoreAccessV1,type StoreAccessV1}from"./🔌️probe/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};
import{fileSharedVerdictPortV1,sharedVerdictAdoptableV1,type SharedVerdictPortV1}from"./🗝️shared-verdict/🟦️.ts";

/** 📐️ The authored numbers of the store gate: the deadline of one probe, how long its verdict counts and the share of that time after which a new probe starts in the background.
 * @see ./🧬️schema/🔣️.json */
export const STORE_GATE_POLICY_V1=schema.definitions.Policy.const;
const TEXTS=schema.definitions.Texts.const;
export type StoreGateAccessV1=StoreAccessV1|"unknown";
/** 🚧️ Why a store was skipped: the typed access and the reason in both languages. */
export type StoreSkipV1=Readonly<{access:Exclude<StoreGateAccessV1,"ok">;en:string;de:string}>;
export type StoreGateV1=Readonly<{settle(store:string|undefined):Promise<StoreGateAccessV1>;open(store:string|undefined):boolean;access(store:string|undefined):StoreGateAccessV1;text(store:string|undefined):Readonly<{en:string;de:string}>|undefined;skip(store:string|undefined):StoreSkipV1|undefined}>;
type Entry={access:StoreGateAccessV1;at:number;probing?:Promise<StoreGateAccessV1>};

/** 🚪️ The gate in front of every synchronous touch of the shared fleet store from a process that must keep answering: a network volume whose opens are held (macOS asks a consent for network volumes once per service and holds every open until it is answered) blocks the calling thread inside the kernel for ever, no timer, abort or heartbeat of that process runs again, and the graph read of a slice worker froze for over an hour. `open` is the only synchronous question and answers `true` only while a probe that ended `ok` is fresh, so a store that does not answer costs nothing and is skipped; a verdict is renewed in the background halfway through its life and shared with the other processes of this machine for a few seconds, so a store that does not answer is probed once per machine and not once per process; `settle` is the awaited question with the deadline of the policy and always ends with a typed access, never with a wait.
 * @see ./🔌️probe/🟦️.ts `probeStoreAccessV1` */
export function createStoreGateV1({probe=probeStoreAccessV1,now=()=>Date.now(),policy=STORE_GATE_POLICY_V1,shared}:Readonly<{probe?:(root:string,deadlineMilliseconds:number)=>Promise<StoreAccessV1>;now?:()=>number;policy?:typeof STORE_GATE_POLICY_V1;shared?:SharedVerdictPortV1}>={}):StoreGateV1{
 const entries=new Map<string,Entry>();
 const entryOf=(store:string):Entry=>{let entry=entries.get(store);if(entry===undefined){entry={access:"unknown",at:-Infinity};entries.set(store,entry);}return entry;};
 const start=(store:string,entry:Entry):Promise<StoreGateAccessV1>=>{
  if(entry.probing!==undefined)return entry.probing;
  const adopted=shared?.read(store);
  if(adopted!==undefined&&sharedVerdictAdoptableV1(adopted,now(),policy.sharedVerdictMilliseconds)){entry.access=adopted.access as StoreGateAccessV1;entry.at=adopted.atMs;return Promise.resolve(entry.access);}
  const probing=probe(store,policy.probeDeadlineMilliseconds).catch((): StoreAccessV1=>"stalled").then(access=>{entry.access=access;entry.at=now();entry.probing=undefined;shared?.write(store,{access,atMs:entry.at});return access as StoreGateAccessV1;});
  entry.probing=probing;
  return probing;
 };
 const fresh=(entry:Entry)=>now()-entry.at<policy.verdictMilliseconds;
 const usable=(store:string|undefined):Entry|undefined=>{
  if(store===undefined||store==="")return undefined;
  const entry=entryOf(store),age=now()-entry.at;
  if(age>=policy.verdictMilliseconds*policy.renewShare)void start(store,entry);
  return entry;
 };
 const access=(store:string|undefined):StoreGateAccessV1=>{const entry=usable(store);return entry===undefined||!fresh(entry)?"unknown":entry.access;};
 return Object.freeze({
  async settle(store){
   if(store===undefined||store==="")return"missing";
   const entry=entryOf(store);
   return fresh(entry)?entry.access:start(store,entry);
  },
  open:store=>access(store)==="ok",
  access,
  text(store){const value=access(store);return value==="ok"?undefined:Object.freeze({en:TEXTS.en[value],de:TEXTS.de[value]});},
  skip(store){const value=access(store);return value==="ok"?undefined:Object.freeze({access:value,en:TEXTS.en[value],de:TEXTS.de[value]});},
 });
}

/** 🗣️ The reason of a store access in both languages. */
export const storeGateTextV1=(access:StoreGateAccessV1):Readonly<{en:string;de:string}>=>Object.freeze({en:TEXTS.en[access],de:TEXTS.de[access]});

/** 🚪️ The gate of this process. */
export const storeGateV1:StoreGateV1=createStoreGateV1({shared:fileSharedVerdictPortV1()});

/** 🚫️ Lets a synchronous write through only while the store passed the gate: otherwise it throws, with the reason in both languages (`<en> / <de>`), before any call that could block reaches the store, so the writer reports it as a failed write that the caller already has to handle. */
export function requireStoreOpenV1(store:string|undefined,gate:StoreGateV1=storeGateV1):void{
 if(gate.open(store))return;
 const skipped=gate.skip(store);
 throw Error(skipped===undefined?"the shared fleet store is not open / der gemeinsame Flottenspeicher ist nicht offen":`${skipped.en} / ${skipped.de}`);
}
