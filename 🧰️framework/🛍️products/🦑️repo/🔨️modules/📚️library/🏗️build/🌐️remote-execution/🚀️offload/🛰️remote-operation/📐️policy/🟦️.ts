import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import catalogue from "../../../../⚙️operations/🔣️catalog.json" with {type:"json"};
import {checkoutTestPathIsV1,type CheckoutTestCutV1,type CheckoutTestOverlayEntryV1} from "../../🔬️checkout-test/📐️policy/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import { refuseBuildV1 } from "../../../../📖️texts/🟦️.ts";

/** 📐️ The authored remote operation policy.
 * @see ../🧬️schema/🔣️.json */
export const REMOTE_OPERATION_POLICY_V1=schema.policy;

/** 🏷️ The platform property under which a worker offers one capability of remote operations. */
export const REMOTE_OPERATION_PROPERTY_V1="semio-operation";

/** 🧩️ One typed argument value: a flag, a count, a token or a list of words, paths or names. */
export type RemoteArgumentValueV1=boolean|number|string|readonly string[];

/** 🎯️ Where an operation runs: one named worker, or any idle worker that has the capability and at least the headroom. */
export type RemoteTargetV1=Readonly<{kind:"worker";name:string}>|Readonly<{kind:"any";capability:string;headroomMegabytes:number}>;

/** 📨️ What the requester ships: a catalogue operation by id with typed arguments (never a shell string), the target, the replica cut it has applied, its language, the declared budget and optionally the changeset delta of the checkout test overlay.
 * @see ../🧬️schema/🔣️.json */
export type RemoteNativeSourceRequestV1=Readonly<{version:1;source:Readonly<{version:1;algorithm:"sha256-path-content-v1";digest:string;files:number}>;platform:"linux"|"win32"|"darwin";arch:"x64"|"arm64"}>;
export type RemoteOperationRequestV1=Readonly<{version:1;kind:"operation";nonce:string;nativeSource?:RemoteNativeSourceRequestV1;operation:Readonly<{id:string;arguments:Readonly<Record<string,RemoteArgumentValueV1>>}>;target:RemoteTargetV1;cut:CheckoutTestCutV1;language:"en"|"de";budget:Readonly<{seconds:number;memoryMegabytes:number}>;overlay?:readonly CheckoutTestOverlayEntryV1[]}>;

/** 🚨️ A typed bilingual fault. */
export type RemoteFaultV1=Readonly<{code:string;en:string;de:string}>;

/** 🧬️ The head of a sealed generation a worker published and the requester adopts by its manifest digest. */
export type RemoteAdoptionV1=Readonly<{manifest:string;origin:string;generation:number;scope:string;identity:string;platform:string;implementation:string;owners?:number}>;

/** 📬️ What the worker answers on the standard output of the action. */
export type RemoteOperationResultV1=Readonly<{version:1;kind:"operation";origin:string;operation:string;status:"done"|"failed";exitCode:number;seconds:number;tail:Readonly<{stdout:string;stderr:string}>;result?:Readonly<Record<string,unknown>>;nativeSource?:import("../🧾️native-source/🟦️.ts").RemoteNativeSourceEvidenceV1;nativeSignature?:string;adoption?:RemoteAdoptionV1;fault?:RemoteFaultV1}>;

/** 📈️ How far a running operation is: counts, rate per minute and seconds left (both `null` while unknown). */
export type RemoteProgressV1=Readonly<{done:number;total:number|null;ratePerMinute:number|null;etaSeconds:number|null}>;

/** 🏷️ One requester-side record of a running remote operation, read by `repo fleet status`. */
export type RemoteRunningV1=Readonly<{version:1;nonce:string;operation:string;worker:string;startedAtMilliseconds:number;requesterPid:number;progress:RemoteProgressV1|null}>;

type Definition="NativeSourceRequest"|"NativeSourceEvidence"|"Policy"|"Request"|"Result"|"Fault"|"Adoption"|"Progress"|"Running"|"Spawned";

/** 🛂️ Validates one value against a named definition of the schema and names the first problem; nothing is thrown. */
export function remoteOperationProblemV1(definition:Definition,value:unknown):string|undefined{
 const errors=validateJsonSchemaSubset({$ref:`#/definitions/${definition}`},value,schema as never);
 return errors.length===0?undefined:String(typeof errors[0]==="string"?errors[0]:(errors[0] as {message?:string}).message??JSON.stringify(errors[0]));
}

/** 💬️ Renders one catalogue text in one language. */
export function remoteOperationTextV1(language:"en"|"de",key:string,variables:Readonly<Record<string,string|number>>={}):string{
 const message=(schema.messages[language] as Readonly<Record<string,string>>)[key];
 if(message===undefined)throw refuseBuildV1("invalid","remote-execution.declared-remote-operation-text-required",{key:String(key)});
 return message.replace(/\{(\w+)\}/gu,(_,name:string)=>String(variables[name]??""));
}

/** 🌍️ One text in both languages, `<en> / <de>`. */
export const remoteOperationBothV1=(key:string,variables:Readonly<Record<string,string|number>>={}):string=>`${remoteOperationTextV1("en",key,variables)} / ${remoteOperationTextV1("de",key,variables)}`;

/** 🚨️ A typed fault with its English and German text (`fault.<code>`). */
export const remoteFaultV1=(code:string,variables:Readonly<Record<string,string|number>>={},spoken:Readonly<{en:Readonly<Record<string,string|number>>;de:Readonly<Record<string,string|number>>}>={en:{},de:{}}):RemoteFaultV1=>({code,en:remoteOperationTextV1("en",`fault.${code}`,{...variables,...spoken.en}),de:remoteOperationTextV1("de",`fault.${code}`,{...variables,...spoken.de})});

/** 🧾️ The one-line form of a fault the scheduler carries as a failure message: `remote-operation/<code>: <en> / <de>`. */
export const remoteFaultLineV1=(fault:RemoteFaultV1):string=>`remote-operation/${fault.code}: ${fault.en} / ${fault.de}`;

/** 🔎️ Reads a fault line back; `undefined` for any other text. */
export function remoteFaultOfLineV1(text:string):RemoteFaultV1|undefined{
 const match=/remote-operation\/([a-z][a-z-]{0,31}): (.+?) \/ ([^]+)$/u.exec(text);
 return match===null||!(REMOTE_OPERATION_POLICY_V1.faults as readonly string[]).includes(match[1]!)?undefined:{code:match[1]!,en:match[2]!,de:match[3]!};
}

/** 🧾️ Whether a decoded request names an operation (the discriminator of the checkout test request file). */
export const remoteOperationIsRequestV1=(value:unknown):boolean=>typeof value==="object"&&value!==null&&(value as {kind?:unknown}).kind==="operation";

/** 📜️ One argument the catalogue declares for a remote operation. */
export type RemoteArgumentSpecV1=Readonly<{name:string;kind:"flag"|"choice"|"token"|"words"|"paths"|"names";flag?:string;values?:readonly string[];pattern?:string;min?:number;max?:number}>;

/** 📜️ The `remote` record of a catalogue operation. */
export type RemoteSpecV1=Readonly<{verb?:string;mode:"allowed";execution:"command";capability:string;memoryMegabytes:number;seconds:number;adopts?:"graph-generation";arguments:readonly RemoteArgumentSpecV1[]}>;

/** 🗂️ One operation of the catalogue that may run remotely: its id (`<operation>` or `<operation> <subcommand>`), the words after `repo` and its record. */
export type RemoteOperationRowV1=Readonly<{id:string;prefix:readonly string[];spec:RemoteSpecV1}>;

type CatalogueOperationV1=Readonly<{name:string;remote?:RemoteSpecV1;subcommands?:readonly Readonly<{name:string;remote?:RemoteSpecV1}>[]}>;

/** 🗂️ The operations a catalogue marks `remote: allowed`, by id; an operation without the record is never in it. */
export function remoteOperationTableV1(source:Readonly<{operations:readonly CatalogueOperationV1[]}>=catalogue as never):ReadonlyMap<string,RemoteOperationRowV1>{
 const rows=new Map<string,RemoteOperationRowV1>();
 for(const operation of source.operations){
  if(operation.remote?.mode==="allowed"){const prefix=[operation.name,...operation.remote.verb===undefined?[]:[operation.remote.verb]];rows.set(prefix.join(" "),{id:prefix.join(" "),prefix,spec:operation.remote});}
  for(const sub of operation.subcommands??[])if(sub.remote?.mode==="allowed"){const prefix=[operation.name,sub.name];rows.set(prefix.join(" "),{id:prefix.join(" "),prefix,spec:sub.remote});}
 }
 return rows;
}

const WORD=/^@?[A-Za-z0-9][A-Za-z0-9._:@/+-]{0,199}$/u;

/** 🧱️ The outcome of resolving a request against the catalogue: the command line after `repo` (`argv`), the positional words (`words`) and the record, or a typed fault. Pure, never a shell string: every word is a declared flag with a validated value or a validated word. */
export type RemoteResolutionV1=Readonly<{ok:true;row:RemoteOperationRowV1;argv:readonly string[];words:readonly string[]}>|Readonly<{ok:false;fault:RemoteFaultV1}>;

/** 🛡️ Authorises and builds one operation: refused unless the table marks the id allowed, every argument must be declared and typed as declared (flag true, choice from its values, token matching its pattern, words, checkout-relative paths or names within their counts), nothing else is accepted. */
export function resolveRemoteOperationV1(table:ReadonlyMap<string,RemoteOperationRowV1>,id:string,args:Readonly<Record<string,RemoteArgumentValueV1>>):RemoteResolutionV1{
 const row=table.get(id),limits=REMOTE_OPERATION_POLICY_V1.limits;
 if(row===undefined)return{ok:false,fault:remoteFaultV1("refused-operation",{operation:id})};
 const refuse=(detail:string):RemoteResolutionV1=>({ok:false,fault:remoteFaultV1("refused-argument",{operation:id,detail})}),declared=new Map(row.spec.arguments.map(item=>[item.name,item]));
 for(const name of Object.keys(args))if(!declared.has(name))return refuse(name);
 const flags:string[]=[],positional:string[]=[];let paths=false;
 for(const item of row.spec.arguments){
  const value=args[item.name],list=value===undefined?[]:Array.isArray(value)?[...value as readonly string[]]:typeof value==="string"?[value]:[];
  if(item.kind==="flag"){if(value===undefined||value===false)continue;if(value!==true)return refuse(item.name);flags.push(item.flag!);continue;}
  if(item.kind==="choice"||item.kind==="token"){
   if(value===undefined)continue;
   if(typeof value!=="string"||value.length>limits.maximumArgumentCharacters)return refuse(item.name);
   if(item.kind==="choice"?!item.values!.includes(value):!new RegExp(item.pattern!,"u").test(value))return refuse(item.name);
   flags.push(`${item.flag!}=${value}`);continue;
  }
  if(value!==undefined&&typeof value!=="string"&&!Array.isArray(value))return refuse(item.name);
  const minimum=item.min??0,maximum=Math.min(item.max??limits.maximumWords,item.kind==="paths"?limits.maximumPaths:limits.maximumWords);
  if(list.length<minimum||list.length>maximum||list.some(entry=>typeof entry!=="string"))return refuse(item.name);
  const pattern=new RegExp(REMOTE_OPERATION_POLICY_V1.clean.namePattern,"u");
  const fine=item.kind==="paths"?checkoutTestPathIsV1:item.kind==="names"?(entry:string)=>pattern.test(entry):(entry:string)=>WORD.test(entry);
  if(!list.every(entry=>entry.length<=limits.maximumArgumentCharacters&&fine(entry)))return refuse(item.name);
  if(item.kind==="paths"&&list.length>0)paths=true;
  positional.push(...list);
 }
 const distinct=new Set(positional);
 const exact=id==="test-file"&&args.json===true&&Object.keys(args).length===2&&distinct.size===positional.length?REMOTE_OPERATION_POLICY_V1.exactTestBudgets.find(item=>item.paths.length===distinct.size&&item.paths.every(path=>distinct.has(path))):undefined;
 const funded=exact===undefined?row:{...row,spec:{...row.spec,seconds:Math.max(row.spec.seconds,Math.min(exact.seconds,REMOTE_OPERATION_POLICY_V1.budget.maximumSeconds))}};
 return{ok:true,row:funded,argv:[...row.prefix,...flags,...paths?["--"]:[],...positional],words:positional};
}

/** ⏱️ The budget a request runs under: the declared time (at most the policy maximum) and the larger of the declared and the catalogue memory. */
export function remoteBudgetV1(row:RemoteOperationRowV1,declared:Readonly<{seconds:number;memoryMegabytes:number}>):Readonly<{seconds:number;memoryMegabytes:number}>{
 const budget=REMOTE_OPERATION_POLICY_V1.budget;
 return{seconds:Math.min(declared.seconds,budget.maximumSeconds,Math.max(row.spec.seconds,1)),memoryMegabytes:Math.min(Math.max(declared.memoryMegabytes,row.spec.memoryMegabytes),budget.maximumMemoryMegabytes)};
}

/** 🧮️ Usable operation memory above the physical reserve shared by concurrent actions. */
export const remoteOperationUsableMegabytesV1=(available:number):number=>Math.max(0,available-REMOTE_OPERATION_POLICY_V1.headroom.reserveMegabytes);

/** 📈️ A follower of the progress an operation prints: the last `<done> of|von|/ <total>` of the text it was given, with the rate per minute and the seconds left derived from the clock of the first and the last sample. Pure apart from the injected clock. */
export function createRemoteProgressV1(now:()=>number):Readonly<{push(text:string):RemoteProgressV1|undefined;current():RemoteProgressV1|undefined}>{
 let first:{done:number;at:number}|undefined,last:RemoteProgressV1|undefined;
 const pattern=/(\d[\d.]*)\s*(?:of|von|\/)\s*(\d[\d.]*)/gu;
 return Object.freeze({
  push(text:string):RemoteProgressV1|undefined{
   let found:RegExpExecArray|null=null;
   for(const match of text.matchAll(pattern))found=match;
   if(found===null)return last;
   const done=Number(found[1]!.replace(/\./gu,"")),total=Number(found[2]!.replace(/\./gu,"")),at=now();
   if(!Number.isSafeInteger(done)||!Number.isSafeInteger(total)||done>total)return last;
   first??={done,at};
   const minutes=(at-first.at)/60000,rate=minutes>0&&done>first.done?Math.round((done-first.done)/minutes*10)/10:null;
   last={done,total,ratePerMinute:rate,etaSeconds:rate===null||rate===0?null:Math.ceil((total-done)/rate*60)};
   return last;
  },
  current:()=>last,
 });
}

/** 💬️ The progress line of an operation in one language. */
export function remoteProgressLineV1(language:"en"|"de",operation:string,worker:string,progress:RemoteProgressV1):string{
 const rate=progress.ratePerMinute===null?"":remoteOperationTextV1(language,"line.rate",{rate:progress.ratePerMinute}),eta=progress.etaSeconds===null?"":remoteOperationTextV1(language,"line.eta",{eta:progress.etaSeconds>=3600?`${Math.round(progress.etaSeconds/360)/10} h`:progress.etaSeconds>=60?`${Math.ceil(progress.etaSeconds/60)} min`:`${progress.etaSeconds} s`});
 return progress.total===null?remoteOperationTextV1(language,"line.progress-open",{operation,worker,done:progress.done,rate}):remoteOperationTextV1(language,"line.progress",{operation,worker,done:progress.done,total:progress.total,rate,eta});
}
