import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {snapshotPreparationMegabytesV1,snapshotPreparationRemoteOperationV1} from "../../../../📸️snapshot/🪶️preparation/🟦️.ts";
import catalogue from "../../../../⚙️operations/🔣️catalog.json" with {type:"json"};
import {CHECKOUT_TEST_POLICY_V1,checkoutTestNeedV1,checkoutTestPathIsV1,checkoutTestWorkspaceIsV1,type CheckoutTestCutV1,type CheckoutTestOverlayEntryV1} from "../../🔬️checkout-test/📐️policy/🟦️.ts";
import {remoteExecutionNeedMegabytesV1} from "../../../🌡️load/🧮️need/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import processMatrix from "../🧾️process-matrix/🔣️.json" with {type:"json"};
import carried from "../🧳️carried-source/🧬️schema/🔣️.json" with {type:"json"};
import { refuseBuildV1 } from "../../../../📖️texts/🟦️.ts";
import {carriedToolRefusalV1} from "../🧳️carried-source/🧰️artifact-tool/🟦️.ts";

/** 📐️ The authored remote operation policy.
 * @see ../🧬️schema/🔣️.json */
export const REMOTE_OPERATION_POLICY_V1=schema.policy;

/** 🏷️ The platform property under which a worker offers one capability of remote operations. */
export const REMOTE_OPERATION_PROPERTY_V1="semio-operation";

/** 🧩️ One typed argument value: a flag, a count, a token or a list of words, paths or names. */
export type RemoteArgumentValueV1=boolean|number|string|readonly string[];

/** 🎯️ Where an operation runs: one named worker, or any idle worker that has the capability and at least the headroom. */
export type RemoteTargetV1=Readonly<{kind:"worker";name:string}>|Readonly<{kind:"any";capability:string;headroomMegabytes:number}>;


/** 🪜️ The implementation of a requester a worker must have reached before it executes the request: the digest of the requester's sealed door and when it was promoted (ms). */
export type RemoteImplementationFloorV1=Readonly<{digest:string;promotedAtMs:number}>;

/** 🪜️ Whether the implementation of a worker is at the floor of a request: it runs the very snapshot of the requester (same digest) or was promoted at or after the floor's promotion time. A worker that knows no implementation is below every floor. A request without a floor is met by every worker. Pure; the independent Python oracle reads the same vectors.
 * @see ./🧪️tests/🪜️floor/🟦️.ts */
export const remoteImplementationFloorMetV1=(floor:RemoteImplementationFloorV1|undefined,have:RemoteImplementationFloorV1|undefined):boolean=>floor===undefined||have!==undefined&&(have.digest===floor.digest||have.promotedAtMs>=floor.promotedAtMs);

/** 🪜️ Whether the request of this operation carries the implementation floor (`implementationFloor.operations` of the policy). */
export const remoteImplementationFloorWantedV1=(operation:string):boolean=>(REMOTE_OPERATION_POLICY_V1.implementationFloor.operations as readonly string[]).includes(operation);

/** 📨️ What the requester ships: a catalogue operation by id with typed arguments (never a shell string), the target, the replica cut it has applied, its language, the declared budget and optionally the changeset delta of the checkout test overlay.
 * @see ../🧬️schema/🔣️.json */
export type RemoteNativeSourceRequestV1=Readonly<{version:1;source:Readonly<{version:1;algorithm:"sha256-path-content-v1";digest:string;files:number}>;platform:"linux"|"win32"|"darwin";arch:"x64"|"arm64"}>;
export type RemoteRetainedSourceRequestV1=Readonly<{version:1;digest:string}>;
export type RemoteOperationRequestV1=Readonly<{version:1;kind:"operation";nonce:string;nativeSource?:RemoteNativeSourceRequestV1;retainedSource?:RemoteRetainedSourceRequestV1;carriedSource?:import("../🧳️carried-source/🟦️.ts").CarriedSourceRequestV1;operation:Readonly<{id:string;arguments:Readonly<Record<string,RemoteArgumentValueV1>>}>;target:RemoteTargetV1;cut:CheckoutTestCutV1;language:"en"|"de";budget:Readonly<{seconds:number;memoryMegabytes:number}>;overlay?:readonly CheckoutTestOverlayEntryV1[];implementationFloor?:RemoteImplementationFloorV1;toolSources?:Readonly<{entries:readonly string[];sources:string}>;pins?:readonly RemotePinV1[];closure?:RemoteClosureV1}>;

/** 🚨️ A typed bilingual fault. */
export type RemoteFaultV1=Readonly<{code:string;en:string;de:string}>;

/** 📦️ One file an operation returns through the content store: its path below the requester output folder (`<target>/<configuration>/<file>`), the sha256 of its content and its size in bytes.
 * @see ../🧬️schema/🔣️.json `Artifact` */
export type RemoteArtifactV1=Readonly<{path:string;sha256:string;bytes:number}>;

/** 🧬️ The head of a sealed generation a worker published and the requester adopts by its manifest digest. */
export type RemoteAdoptionV1=Readonly<{manifest:string;origin:string;generation:number;scope:string;identity:string;platform:string;implementation:string;owners?:number}>;

/** 📬️ What the worker answers on the standard output of the action. */
export type RemoteOperationResultV1=Readonly<{version:1;kind:"operation";origin:string;operation:string;status:"done"|"failed";exitCode:number;seconds:number;tail:Readonly<{stdout:string;stderr:string}>;result?:Readonly<Record<string,unknown>>;nativeSource?:import("../🧾️native-source/🟦️.ts").RemoteNativeSourceEvidenceV1;nativeSignature?:string;adoption?:RemoteAdoptionV1;artifacts?:readonly RemoteArtifactV1[];fault?:RemoteFaultV1}>;

/** 📈️ How far a running operation is: counts, rate per minute and seconds left (both `null` while unknown). */
export type RemoteProgressV1=Readonly<{done:number;total:number|null;ratePerMinute:number|null;etaSeconds:number|null}>;

/** 🏷️ One requester-side record of a running remote operation, read by `repo fleet status`. */
export type RemoteRunningV1=Readonly<{version:1;nonce:string;operation:string;worker:string;startedAtMilliseconds:number;requesterPid:number;progress:RemoteProgressV1|null}>;

type Definition="CarriedSourceRequest"|"RetainedSourceRequest"|"NativeSourceRequest"|"NativeSourceEvidence"|"Policy"|"Request"|"Result"|"Fault"|"Adoption"|"Progress"|"Running"|"Spawned";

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
export type RemoteArgumentSpecV1=Readonly<{name:string;kind:"flag"|"choice"|"token"|"words"|"paths"|"names"|"output";flag?:string;values?:readonly string[];pattern?:string;characters?:number;min?:number;max?:number}>;

/** 📜️ The `remote` record of a catalogue operation. */
export type RemoteSpecV1=Readonly<{verb?:string;mode:"allowed";execution:"command";capability:string;memoryMegabytes:number;measuredBy?:"paths";seconds:number;adopts?:"graph-generation";arguments:readonly RemoteArgumentSpecV1[]}>;

/** 🗂️ One operation of the catalogue that may run remotely: its id (`<operation>` or `<operation> <subcommand>`), the words after `repo` and its record. */
export type RemoteOperationRowV1=Readonly<{id:string;prefix:readonly string[];spec:RemoteSpecV1}>;

type CatalogueOperationV1=Readonly<{name:string;remote?:RemoteSpecV1;subcommands?:readonly Readonly<{name:string;remote?:RemoteSpecV1}>[]}>;

const dedicatedCommandTokenV1=(name:string|undefined):boolean=>name!==undefined&&REMOTE_OPERATION_POLICY_V1.dedicatedCommandTokens.includes(name);

/** 🗂️ The operations a catalogue marks `remote: allowed`, by id, plus the fixed registrations their own schemas own (the retained Process matrix and the Cargo command in a carried source); an operation without the record is never in it.
 * @see ../🧾️process-matrix/🔣️.json
 * @see ../🧳️carried-source/🧬️schema/🔣️.json */
export function remoteOperationTableV1(source:Readonly<{operations:readonly CatalogueOperationV1[]}>=catalogue as never):ReadonlyMap<string,RemoteOperationRowV1>{
 const rows=new Map<string,RemoteOperationRowV1>();
 for(const operation of source.operations){
  if(dedicatedCommandTokenV1(operation.name))continue;
  if(operation.remote?.mode==="allowed"){const prefix=[operation.name,...operation.remote.verb===undefined?[]:[operation.remote.verb]];rows.set(prefix.join(" "),{id:prefix.join(" "),prefix,spec:operation.remote});}
  for(const sub of operation.subcommands??[])if(sub.remote?.mode==="allowed"){const prefix=[operation.name,sub.name];rows.set(prefix.join(" "),{id:prefix.join(" "),prefix,spec:sub.remote});}
 }
 for(const registration of [processMatrix.registration,carried.registration])rows.set(registration.id,{id:registration.id,prefix:registration.prefix,spec:registration.spec as RemoteSpecV1});
 return rows;
}

const WORD=/^@?[A-Za-z0-9][A-Za-z0-9._:@/+-]{0,199}$/u;

/** 🧱️ The outcome of resolving a request against the catalogue: the command line after `repo` (`argv`), the positional words (`words`) and the record, or a typed fault. Pure, never a shell string: every word is a declared flag with a validated value or a validated word. */
export type RemoteResolutionV1=Readonly<{ok:true;row:RemoteOperationRowV1;argv:readonly string[];words:readonly string[]}>|Readonly<{ok:false;fault:RemoteFaultV1}>;

/** 🪶️ The memory of a carried Cargo call that needs less than its registration declares (`policy.lighter` of the carried source, with the reason): every argument it names has exactly the named value; `undefined` for every other call. The requester and the worker read it from the same place, so both book the same.
 * @see ../🧳️carried-source/🧬️schema/🔣️.json */
export function remoteLighterMemoryMegabytesV1(id:string,values:Readonly<Record<string,RemoteArgumentValueV1>>):number|undefined{
 const lighter=carried.policy.lighter;
 return id===carried.registration.id&&Object.entries(lighter.arguments).every(([name,value])=>values[name]===value)?lighter.memoryMegabytes:undefined;
}

/** 🛡️ Authorises and builds one operation: refused unless the table marks the id allowed, every argument must be declared and typed as declared (flag true, choice from its values, token matching its pattern, words, checkout-relative paths or names within their counts), nothing else is accepted. */
export function resolveRemoteOperationV1(table:ReadonlyMap<string,RemoteOperationRowV1>,id:string,args:Readonly<Record<string,RemoteArgumentValueV1>>):RemoteResolutionV1{
 const row=table.get(id),limits=REMOTE_OPERATION_POLICY_V1.limits;
 const command=row?.prefix[0]==="build"?row.prefix[1]:row?.prefix[0];
 if(row===undefined||dedicatedCommandTokenV1(id.split(" ",1)[0])||dedicatedCommandTokenV1(command))return{ok:false,fault:remoteFaultV1("refused-operation",{operation:id})};
 const refuse=(detail:string):RemoteResolutionV1=>({ok:false,fault:remoteFaultV1("refused-argument",{operation:id,detail})}),declared=new Map(row.spec.arguments.map(item=>[item.name,item]));
 for(const name of Object.keys(args))if(!declared.has(name))return refuse(name);
 const tooled=carriedToolRefusalV1(args);
 if(tooled!==undefined)return{ok:false,fault:remoteFaultV1("refused-argument",{operation:id},tooled)};
 const flags:string[]=[],positional:string[]=[];let paths=false;
 for(const item of row.spec.arguments){
  const value=args[item.name],list=value===undefined?[]:Array.isArray(value)?[...value as readonly string[]]:typeof value==="string"?[value]:[];
  if(item.kind==="output"){if(value!==undefined&&(typeof value!=="string"||value===""||value.length>limits.maximumArgumentCharacters))return refuse(item.name);continue;}
  if(item.kind==="flag"){if(value===undefined||value===false)continue;if(value!==true)return refuse(item.name);flags.push(item.flag!);continue;}
  if(item.kind==="choice"||item.kind==="token"){
   if(value===undefined)continue;
   if(typeof value!=="string"||value.length>(item.characters??limits.maximumArgumentCharacters))return refuse(item.name);
   if(item.kind==="choice"?!item.values!.includes(value):!new RegExp(item.pattern!,"u").test(value))return refuse(item.name);
   flags.push(`${item.flag!}=${value}`);continue;
  }
  if(value!==undefined&&typeof value!=="string"&&!Array.isArray(value))return refuse(item.name);
  const minimum=item.min??0,maximum=Math.min(item.max??limits.maximumWords,item.kind==="paths"?limits.maximumPaths:limits.maximumWords);
  if(value===undefined&&minimum>0){const variables={operation:id,detail:item.name};return {ok:false,fault:{code:"refused-argument",en:remoteOperationTextV1("en","fault.required-argument",variables),de:remoteOperationTextV1("de","fault.required-argument",variables)}};}
  if(list.length<minimum||list.length>maximum||list.some(entry=>typeof entry!=="string"))return refuse(item.name);
  const pattern=new RegExp(REMOTE_OPERATION_POLICY_V1.clean.namePattern,"u");
  const fine=item.kind==="paths"?(item.name==="workspace"&&(id==="cargo build"||id==="cargo check"||id===carried.registration.id)?checkoutTestWorkspaceIsV1:checkoutTestPathIsV1):item.kind==="names"?(entry:string)=>pattern.test(entry):(entry:string)=>WORD.test(entry);
  if(!list.every(entry=>entry.length<=limits.maximumArgumentCharacters&&fine(entry)))return refuse(item.name);
  if(item.kind==="paths"&&list.length>0)paths=true;
  positional.push(...list);
 }
 const distinct=new Set(positional);
 const exact=id==="test-file"&&args.json===true&&Object.keys(args).length===2&&distinct.size===positional.length?REMOTE_OPERATION_POLICY_V1.exactTestBudgets.find(item=>item.paths.length===distinct.size&&item.paths.every(path=>distinct.has(path))):undefined;
 const funded=exact===undefined?row:{...row,spec:{...row.spec,seconds:Math.max(row.spec.seconds,Math.min(exact.seconds,REMOTE_OPERATION_POLICY_V1.budget.maximumSeconds))}},lighter=remoteLighterMemoryMegabytesV1(id,args);
 return{ok:true,row:lighter===undefined?funded:{...funded,spec:{...funded.spec,memoryMegabytes:lighter}},argv:[...row.prefix,...flags,...paths?["--"]:[],...positional],words:positional};
}

/** 🧱️ How an operation is budgeted by the learned peak of the workspace it names, `undefined` for every other operation.
 * @see ../🧬️schema/🔣️.json */
export function remoteWorkspaceMeasuredV1(id:string):Readonly<{argument:string;unmeasuredMegabytes:number;minimumMegabytes:number}>|undefined{
 const rows:Readonly<Record<string,Readonly<{argument:string;unmeasuredMegabytes:number;minimumMegabytes:number}>>>=REMOTE_OPERATION_POLICY_V1.workspaceMeasured;
 return Object.hasOwn(rows,id)?rows[id]:undefined;
}

/** 🏗️ The memory one workspace asks for: its learned peak with the margin of the measured checkout tests between the minimum of the operation and their maximum, else the megabytes of a workspace nobody measured; `undefined` for an operation not measured by its workspace. Pure.
 * @see ../🧪️tests/🧱️workspace-peak/🐍️.py */
export function remoteWorkspaceMemoryMegabytesV1(id:string,learned:number|undefined):number|undefined{
 const rule=remoteWorkspaceMeasuredV1(id);
 if(rule===undefined)return undefined;
 const need=checkoutTestNeedV1(undefined,learned);
 return need===undefined?rule.unmeasuredMegabytes:Math.max(rule.minimumMegabytes,need);
}

/** 🔻️ The memory an operation is budgeted with at least: its declared default, or for an operation measured by its paths the lower bound of a measured need (a measurement may be smaller than the default, never smaller than that). */
export function remoteMemoryFloorMegabytesV1(row:RemoteOperationRowV1):number{
 const workspace=remoteWorkspaceMeasuredV1(row.id),execution=workspace!==undefined?workspace.minimumMegabytes:row.spec.measuredBy===undefined?row.spec.memoryMegabytes:Math.min(row.spec.memoryMegabytes,CHECKOUT_TEST_POLICY_V1.measured.minimumMegabytes);
 return snapshotPreparationRemoteOperationV1(row.id)?Math.max(execution,snapshotPreparationMegabytesV1):execution;
}

/** 📏️ The memory an operation asks a worker for: the declared default, or for an operation measured by its paths the largest need among them, each path by the rule of the checkout tests: its measured peak (margin and bounds of the checkout test policy), else its declared row of the file budget table, else the megabytes of the gate class of a test file (at most the declared default), so a file asks for the same memory on either route. The one number placement, ranking and the worker's headroom check share. Pure.
 * @see ../🧬️schema/🔣️.json
 * @see ../../../🌡️load/🧮️need/🧬️schema/🔣️.json */
export function remoteMeasuredMemoryMegabytesV1(row:RemoteOperationRowV1,paths:readonly string[],learned:(path:string)=>number|undefined,declared:(path:string)=>number|undefined=()=>undefined):number{
 if(row.spec.measuredBy!=="paths"||paths.length===0)return row.spec.memoryMegabytes;
 return Math.max(...paths.map(path=>checkoutTestNeedV1(declared(path),learned(path))??Math.min(row.spec.memoryMegabytes,remoteExecutionNeedMegabytesV1("test-file"))));
}

/** ⏱️ The budget a request runs under: the declared time (at most the policy maximum) and the larger of the declared and the floor memory of the operation. */
export function remoteBudgetV1(row:RemoteOperationRowV1,declared:Readonly<{seconds:number;memoryMegabytes:number}>):Readonly<{seconds:number;memoryMegabytes:number}>{
 const budget=REMOTE_OPERATION_POLICY_V1.budget;
 return{seconds:Math.min(declared.seconds,budget.maximumSeconds,Math.max(row.spec.seconds,1)),memoryMegabytes:Math.min(Math.max(declared.memoryMegabytes,remoteMemoryFloorMegabytesV1(row)),budget.maximumMemoryMegabytes)};
}

/** 🧮️ Usable operation memory above the physical reserve shared by concurrent actions. */
export const remoteOperationUsableMegabytesV1=(available:number):number=>Math.max(0,available-REMOTE_OPERATION_POLICY_V1.headroom.reserveMegabytes);

/** 📈️ Reads item counts from complete operation output lines and estimates the rate within the current phase. */
export function createRemoteProgressV1(now:()=>number):Readonly<{push(text:string):RemoteProgressV1|undefined;current():RemoteProgressV1|undefined}>{
 let first:{done:number;at:number}|undefined,last:RemoteProgressV1|undefined;
  let pending="";
 const pattern=/(\d[\d.]*)\s*(?:of|von|\/)\s*(\d[\d.]*)/gu;
  const diagnostic=/^\[(?:cargo-provenance|repo cargo|capacity|tools)\]/u;
 return Object.freeze({
  push(text:string):RemoteProgressV1|undefined{
    const lines=(pending+text).split(/[\r\n]/u);
    pending=(lines.pop()??"").slice(-REMOTE_OPERATION_POLICY_V1.limits.maximumTailCharacters);
    for(const line of lines){
     if(diagnostic.test(line))continue;
     const found=[...line.matchAll(pattern)].at(-1);
     if(found===undefined)continue;
     const done=Number(found[1]!.replace(/\./gu,"")),total=Number(found[2]!.replace(/\./gu,"")),at=now();
     if(!Number.isSafeInteger(done)||!Number.isSafeInteger(total)||total<1||done>total)continue;
     if(first===undefined||last===undefined||last.total!==total||done<last.done)first={done,at};
     const minutes=(at-first.at)/60000,rate=minutes>0&&done>first.done?Math.round((done-first.done)/minutes*10)/10:null;
     last={done,total,ratePerMinute:rate,etaSeconds:rate===null||rate===0?null:Math.ceil((total-done)/rate*60)};
    }
   return last;
  },
  current:()=>last,
 });
}

/** ⏳️ The remaining time of an operation as hours, minutes or seconds. */
export const remoteEtaTextV1=(seconds:number):string=>seconds>=3600?`${Math.round(seconds/360)/10} h`:seconds>=60?`${Math.ceil(seconds/60)} min`:`${seconds} s`;

/** 💬️ The progress line of an operation in one language. */
export function remoteProgressLineV1(language:"en"|"de",operation:string,worker:string,progress:RemoteProgressV1):string{
 const rate=progress.ratePerMinute===null?"":remoteOperationTextV1(language,"line.rate",{rate:progress.ratePerMinute}),eta=progress.etaSeconds===null?"":remoteOperationTextV1(language,"line.eta",{eta:remoteEtaTextV1(progress.etaSeconds)});
 return progress.total===null?remoteOperationTextV1(language,"line.progress-open",{operation,worker,done:progress.done,rate}):remoteOperationTextV1(language,"line.progress",{operation,worker,done:progress.done,total:progress.total,rate,eta});
}

/** 🔎️ The part of a failed worker's output that tells why it failed: without the run footer (`Run <id> ended with exit code N: ...`), the bracketed capacity and implementation notices and the compiler command lines (`process didn't exit successfully: `rustc ...``, with the `Caused by:` line above). When compiler diagnostics (`error:` or `error[E....]:` blocks, each up to its blank line, with their `-->` location lines) other than the closing summaries (`could not compile`, `aborting due to`) are present, the tail is those blocks followed by the summaries, bounded to the FIRST `characters` (the first error is the cause, the rest cascades); otherwise the remaining lines, bounded to the last `characters`.
 * @see ../🧪️tests/failure-tail.json the vectors, ../🧪️tests/failure-tail.py the independent oracle */
export function remoteFailureTailV1(text:string,characters:number,diagnosticsOnly=false):string{
 const noise=/^(Run \S+ ended with exit code|\[(capacity|implementation)\]|Reading the project graph slice|\[repo\] still working)/u,command=/process didn't exit successfully:/u,all=text.split("\n"),lines:string[]=[];
 for(const [at,line] of all.entries())if(!noise.test(line)&&!command.test(line)&&!(/^Caused by:\s*$/u.test(line)&&command.test(all[at+1]??"")))lines.push(line);
 const starts=/^error(\[E\d+\])?:/u,summary=/^error: (could not compile|aborting due to)/u,blocks:string[][]=[];
 for(let at=0;at<lines.length;at++)if(starts.test(lines[at]!)){const block=[lines[at]!];while(++at<lines.length&&lines[at]!.trim()!=="")block.push(lines[at]!);blocks.push(block);}
 const cause=blocks.filter(block=>!summary.test(block[0]!)),closing=blocks.filter(block=>summary.test(block[0]!));
 if(cause.length===0&&!diagnosticsOnly)return lines.join("\n").trim().slice(-characters);
 return [...cause,...closing].map(block=>block.join("\n")).join("\n\n").slice(0,characters);
}

/** 📌️ One file whose exact content the requester pins: the path (relative to the checkout) and its sha256. */
export type RemotePinV1=Readonly<{path:string;sha256:string}>;

/** 📌️ One run of the closure digest: the first path of the run, the number of its entries and their sha256. */
export type RemoteClosureGroupV1=Readonly<{from:string;files:number;sha256:string}>;
/** 📌️ The closure digest of the workspace of a request: the workspace directory, the number of entries, the total digest and the runs.
 * @see ../🧬️schema/🔣️.json `Closure` */
export type RemoteClosureV1=Readonly<{workspace:string;files:number;digest:string;groups:readonly RemoteClosureGroupV1[]}>;

/** 📌️ Whether the request of this operation carries content pins (`pins.operations` of the policy).
 * @see ../🧬️schema/🔣️.json `Policy.pins` */
export const remotePinsWantedV1=(operation:string):boolean=>(REMOTE_OPERATION_POLICY_V1.pins.operations as readonly string[]).includes(operation);
