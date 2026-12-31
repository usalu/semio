import {mkdtempSync,realpathSync,rmSync} from "node:fs";
import {homedir} from "node:os";
import {basename,dirname,join,posix,resolve} from "node:path";
import {compileJsonSchemaSubset,type CompiledJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {hostCapacityDirectoryV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🗂️directory/🟦️.ts";
import testFilePolicy from "../../../../🔬️test-file/🔣️.json" with {type:"json"};
import {proveRemoteExecutionSandboxV1,REMOTE_EXECUTION_SANDBOX_PROBE_V1,type RemoteExecutionSandboxProofV1} from "../../../🔒️sandbox/🟦️.ts";
import {remoteOperationIsRequestV1} from "../../🛰️remote-operation/📐️policy/🟦️.ts";
import type {CheckoutTestBeginV1,RemoteExecutionCheckoutTestsV1} from "../👷️worker/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🚧️ The fence table: what a checkout test may write, what it may not read or start and which environment it gets.
 * @see ./🧬️schema/🔣️.json */
export const CHECKOUT_FENCE_POLICY_V1=schema.definitions.Policy.const;
const P=CHECKOUT_FENCE_POLICY_V1;

/** 🏷️ The checkout tests the fence is for: a test `file` run in the checkout, the `tests` or the `typecheck` of a changeset run in its copy. */
export type CheckoutFenceKindV1="file"|"tests"|"typecheck";
/** 🧱️ What one profile is built from, every path already the one the kernel knows: the folders that may be written, the secrets, the identity folders (their public files stay readable) and the live files a changeset changes. */
export type CheckoutFenceRulesV1=Readonly<{writable:readonly string[];secrets:readonly string[];identities:readonly string[];changed:readonly string[]}>;
/** 🚨️ One refusal of the fence: the rule, the paths it is about and whether the kernel ended the program. */
export type CheckoutFenceViolationV1=Readonly<{rule:"write"|"live-text"|"secret"|"service-manager"|"program";paths:readonly string[];ended?:boolean}>;
/** 🧾️ What the answer of a fenced run says about its fence. */
export type CheckoutTestFenceV1=Readonly<{version:1;fenced:true;violations:readonly CheckoutFenceViolationV1[];unjudged?:"own-sandbox"}>;
/** 🗺️ Gives the path the kernel knows a path by. */
export type CheckoutFenceRealV1=(path:string)=>string;

/** 🧭️ The path the kernel knows `path` by: links resolved and the spelling of the disk for the part that exists (`/var` is `/private/var`), the rest as given. */
export const checkoutFenceRealV1:CheckoutFenceRealV1=path=>{
 const rest:string[]=[];
 for(let at=resolve(path);;){
  try{return join(realpathSync.native(at),...rest);}
  catch{const parent=dirname(at);if(parent===at)return resolve(path);rest.unshift(basename(at));at=parent;}
 }
};

/** 🔎️ Which checkout test a request is, `undefined` for everything the fence is not for: a remote operation (`cargo carried` among them), a cargo gate (compiling has its own ways) and anything that is no request. */
export function checkoutFenceKindV1(value:unknown):CheckoutFenceKindV1|undefined{
 if(typeof value!=="object"||value===null||remoteOperationIsRequestV1(value))return undefined;
 const request=value as {file?:unknown;overlay?:{gate?:{kind?:unknown}}};
 if(typeof request.file!=="string")return undefined;
 if(request.overlay===undefined)return "file";
 const kind=request.overlay.gate?.kind;
 return kind==="tests"||kind==="typecheck"?kind:undefined;
}

/** 🌱️ The environment of a fenced run: only the listed names and prefixes, never a name that carries a banned word, then the values the fence sets and the temporary folder of the run. Pure. */
export function checkoutFenceEnvironmentV1(environment:Readonly<Record<string,string|undefined>>,temporary:string):Record<string,string>{
 const rule=P.environment,allowed=(name:string):boolean=>(rule.names.includes(name)||rule.prefixes.some(prefix=>name.startsWith(prefix)))&&!rule.banned.some(word=>name.toLowerCase().includes(word));
 return{...Object.fromEntries(Object.entries(environment).filter((row):row is [string,string]=>row[1]!==undefined&&allowed(row[0]))),...rule.set,...Object.fromEntries(rule.temporary.map(name=>[name,temporary]))};
}

/** 📐️ The rules of one run: its copy, temporary and verdict folders and the writable rows of its kind, the secrets, the identity folders and the changed files of the live checkout. */
export function checkoutFenceRulesV1(input:Readonly<{kind:CheckoutFenceKindV1;checkout:string;state:string;home:string;capacity:string;temporary:string;copy?:string;verdict?:string;changed:readonly string[]}>,real:CheckoutFenceRealV1=checkoutFenceRealV1):CheckoutFenceRulesV1{
 const base:Readonly<Record<string,string>>={state:input.state,checkout:input.checkout,capacity:input.capacity,home:input.home,root:"/"},at=(row:Readonly<{at:string;path:string}>):string=>row.path===""?base[row.at]!:posix.resolve(base[row.at]!,row.path),known=(paths:readonly (string|undefined)[]):string[]=>[...new Set(paths.filter((path):path is string=>path!==undefined).map(real))];
 return Object.freeze({
  writable:known([input.copy,input.temporary,input.verdict,...P.writable.filter(row=>row.kinds.includes(input.kind)).map(at)]),
  secrets:known(P.secrets.map(at)),
  identities:known([input.state,posix.join(input.checkout,".cache")].map(folder=>posix.join(folder,P.identity.folder))),
  changed:known(input.changed.map(path=>posix.join(input.checkout,path))),
 });
}

/** 📜️ The macOS profile of one fenced run. Everything stays allowed but writes outside the writable folders, reading secrets and private identity files, reading a changed live file (the kernel ends the reader, so no test swallows the refusal and passes) and starting the service manager or a refused program. */
export function checkoutFenceProfileV1(rules:CheckoutFenceRulesV1):string{
 const subpath=(path:string):string=>`(subpath ${JSON.stringify(path)})`,literal=(path:string):string=>`(literal ${JSON.stringify(path)})`;
 return [
  "(version 1)","(allow default)",
  "(deny file-write*)",
  `(allow file-write* ${[...rules.writable,...P.devices].map(subpath).join(" ")} ${literal(P.terminalRecord)})`,
  `(deny file-read-data ${rules.secrets.map(subpath).join(" ")})`,
  ...rules.identities.map(path=>`(deny file-read-data (require-all ${subpath(path)} (require-not (regex #"${P.identity.public}"))))`),
  ...rules.changed.length===0?[]:[`(deny file-read-data ${rules.changed.map(literal).join(" ")} (with send-signal SIGKILL))`],
  `(deny process-exec* ${[...P.serviceManager,...P.refusedPrograms].map(literal).join(" ")})`,
  `(allow process-exec* (with no-sandbox) ${P.freePrograms.map(literal).join(" ")})`,
 ].join("\n");
}

/** 💬️ One text of the fence in both languages, `<en> / <de>`. */
export const checkoutFenceTextV1=(key:keyof typeof schema.texts,detail:string=""):string=>(["en","de"] as const).map(language=>schema.texts[key][language].replace("{detail}",()=>detail.slice(0,200))).join(" / ");

/** 🚫️ Why this machine cannot set the fence, in words; `undefined` when it can: macOS only (the bubblewrap wrapper of compile units binds one writable tree and hides whole systems, not single files, so it cannot keep these rules yet) and only when the probe of this very profile confines. */
export async function checkoutFenceRefusalV1(input:Readonly<{platform:string;profile:string;prove:RemoteExecutionSandboxProofV1;signal?:AbortSignal}>):Promise<string|undefined>{
 if(input.platform!=="darwin")return checkoutFenceTextV1("platform",input.platform);
 const answer=await input.prove([P.launcher,"-p",input.profile,"/usr/bin/true"],REMOTE_EXECUTION_SANDBOX_PROBE_V1.timeoutMilliseconds,input.signal);
 return answer.kind==="confines"?undefined:checkoutFenceTextV1("probe",answer.detail);
}

const textsOf=(value:unknown,out:string[]):string[]=>{
 if(typeof value==="string")out.push(value);
 else if(typeof value==="object"&&value!==null)for(const child of Object.values(value))textsOf(child,out);
 return out;
};
const REFUSALS=[/operation not permitted, [a-z0-9]+ '([^'\n]+)'(?: -> '([^'\n]+)')?/giu,/([^:\n]*\/[^:\n]*): Operation not permitted/gu,/operation not permitted: (\/[^\n]+)/gu];

/** 🩺️ What the fence did to a run that ended: for one that failed, the refused paths of its output with their rules, or that it needed a sandbox of its own; for one whose program was killed while live files were closed, those files. A path that may be written is nobody's refusal. */
export function checkoutFenceJudgeV1(input:Readonly<{exitCode:number;stdout:string;stderr:string;cwd:string;rules:CheckoutFenceRulesV1}>,real:CheckoutFenceRealV1=checkoutFenceRealV1):CheckoutTestFenceV1{
 let parsed:unknown;
 try{parsed=JSON.parse(input.stdout);}catch{parsed=input.stdout;}
 const text=[...textsOf(parsed,[]),input.stderr].join("\n"),failed=input.exitCode!==0,under=(path:string,folder:string):boolean=>path===folder||path.startsWith(folder.replace(/\/$/u,"")+"/"),found=new Map<CheckoutFenceViolationV1["rule"],Set<string>>();
 if(failed&&P.markers.ownSandbox.some(marker=>text.includes(marker)))return{version:1,fenced:true,violations:[],unjudged:"own-sandbox"};
 const rule=(path:string):CheckoutFenceViolationV1["rule"]|undefined=>input.rules.changed.includes(path)?"live-text":[...input.rules.secrets,...input.rules.identities].some(folder=>under(path,folder))?"secret":P.serviceManager.includes(path)?"service-manager":P.systemPrograms.some(prefix=>path.startsWith(prefix))?"program":input.rules.writable.some(folder=>under(path,folder))||P.devices.some(folder=>under(path,folder))?undefined:"write";
 if(failed)for(const line of text.split("\n"))for(const pattern of REFUSALS)for(const match of line.matchAll(pattern))for(const named of match.slice(1)){
  if(named===undefined)continue;
  const path=real(posix.resolve(input.cwd,named.trim())),broken=rule(path);
  if(broken!==undefined)found.set(broken,(found.get(broken)??new Set()).add(path.slice(0,1024)));
 }
 const violations:CheckoutFenceViolationV1[]=[...found].map(([name,paths])=>({rule:name,paths:[...paths].slice(0,16)}));
 if(input.rules.changed.length>0&&!found.has("live-text")&&(input.exitCode===137||P.markers.killed.some(marker=>text.includes(marker))))violations.push({rule:"live-text",paths:input.rules.changed.slice(0,16),ended:true});
 return{version:1,fenced:true,violations:violations.slice(0,8)};
}

/** 🗣️ The lines that tell a requester what the fence did, one per refusal and language. */
export function checkoutFenceLinesV1(fence:CheckoutTestFenceV1):string{
 const rows=[...fence.violations.map(row=>({key:row.ended?"ended" as const:row.rule,tail:`: ${row.paths.join(", ")} [${row.rule}]`})),...fence.unjudged===undefined?[]:[{key:fence.unjudged,tail:""}]];
 return rows.flatMap(row=>(["en","de"] as const).map(language=>`[fence] ${schema.texts[row.key][language]}${row.tail}\n`)).join("");
}

/** 📦️ The auxiliary metadata entry of a fenced run: its JSON text. */
export const checkoutTestFenceEntryV1=(fence:CheckoutTestFenceV1):Readonly<{type_url:string;value:Uint8Array}>=>Object.freeze({type_url:P.typeUrl,value:new TextEncoder().encode(JSON.stringify(fence))});

let contract:CompiledJsonSchemaSubset|undefined;
/** 📖️ The fence an answer reports; `undefined` when it carries none or one that breaks the shape, as the answer of an older worker does. */
export function checkoutTestFenceOfV1(metadata:Readonly<{auxiliary_metadata?:readonly Readonly<{type_url:string;value:Uint8Array}>[]}>|undefined):CheckoutTestFenceV1|undefined{
 const entry=metadata?.auxiliary_metadata?.find(row=>row.type_url===P.typeUrl);
 if(entry===undefined)return undefined;
 let value:unknown;
 try{value=JSON.parse(new TextDecoder().decode(entry.value));}catch{return undefined;}
 contract??=compileJsonSchemaSubset({$ref:"#/definitions/FenceEntry"},schema);
 return contract.validate(value)[0]===undefined?value as CheckoutTestFenceV1:undefined;
}

/** 🏅️ Whether a verdict may be called official as far as its fence goes: the run was fenced, the fence refused nothing and the test could be judged. */
export const checkoutTestOfficialV1=(fence:CheckoutTestFenceV1|undefined):boolean=>fence!==undefined&&fence.violations.length===0&&fence.unjudged===undefined;

/** 🪡️ The seams of the fence: a test injects the host, the probe and where the run's folders lie. */
export type CheckoutFencePortsV1=Readonly<{root:string;platform?:string;prove?:RemoteExecutionSandboxProofV1;temporaryParent?:string;home?:string;real?:CheckoutFenceRealV1}>;

/** 🚧️ The checkout tests of a worker behind the fence: a run of a test file, test gate or type check starts inside the sandbox with the allowed environment and its answer says what the fence did; a machine that cannot set the fence refuses them. Every other request passes unchanged. A test that needs a sandbox of its own is answered as an unmet condition, never as a failed test.
 * @see ./🧬️schema/🔣️.json, ../👷️worker/🟦️.ts */
export function fencedCheckoutTestsV1(inner:RemoteExecutionCheckoutTestsV1,ports:CheckoutFencePortsV1):RemoteExecutionCheckoutTestsV1{
 const platform=ports.platform??process.platform,prove=ports.prove??proveRemoteExecutionSandboxV1,real=ports.real??checkoutFenceRealV1,refuse=(message:string):CheckoutTestBeginV1=>({kind:"refuse",reason:"not-ready",message});
 const begin:RemoteExecutionCheckoutTestsV1["begin"]=async(bytes,signal,inputs,note)=>{
  let value:unknown;
  try{value=JSON.parse(new TextDecoder().decode(bytes));}catch{value=undefined;}
  const kind=checkoutFenceKindV1(value);
  if(kind===undefined)return inner.begin(bytes,signal,inputs,note);
  const unable=await checkoutFenceRefusalV1({platform,profile:"(version 1)(allow default)(deny file-write*)",prove,signal});
  if(unable!==undefined)return refuse(unable);
  const begun=await inner.begin(bytes,signal,inputs,note);
  if(begun.kind!=="run"||begun.answer!==undefined||begun.argv.length===0)return begun;
  let temporary:string|undefined;
  const dispose=():void=>{begun.dispose();if(temporary!==undefined)rmSync(temporary,{recursive:true,force:true});};
  try{
   temporary=real(mkdtempSync(join(ports.temporaryParent??P.temporaryParent,"semio-fence-")));
   const request=value as {overlay?:{entries:readonly {path:string}[]}},verdict=begun.env[testFilePolicy.result.variable],home=ports.home??begun.env.HOME??homedir();
   const rules=checkoutFenceRulesV1({kind,checkout:ports.root,state:begun.env[P.environment.state]??join(ports.root,".cache"),home,capacity:hostCapacityDirectoryV1(begun.env,platform as NodeJS.Platform,home),temporary,...request.overlay===undefined?{}:{copy:begun.cwd},...verdict===undefined?{}:{verdict:dirname(verdict)},changed:request.overlay?.entries.map(row=>row.path)??[]},real),profile=checkoutFenceProfileV1(rules),cwd=real(begun.cwd),broken=await checkoutFenceRefusalV1({platform,profile,prove,signal});
   if(broken!==undefined){dispose();return refuse(broken);}
   return{
    ...begun,argv:[P.launcher,"-p",profile,...begun.argv],env:checkoutFenceEnvironmentV1(begun.env,temporary),dispose,
    async finish(streams){
     const decoder=new TextDecoder(),fence=checkoutFenceJudgeV1({exitCode:streams.exitCode,stdout:decoder.decode(streams.stdout),stderr:decoder.decode(streams.stderr),cwd,rules},real),lines=checkoutFenceLinesV1(fence);
     try{
      const answer=await begun.finish(lines===""?streams:{...streams,stderr:Buffer.concat([streams.stderr,new TextEncoder().encode(lines)])}),auxiliary=[checkoutTestFenceEntryV1(fence)];
      return fence.unjudged===undefined?{...answer,auxiliary}:{...checkoutFenceUnjudgedV1(answer),auxiliary};
     }finally{rmSync(temporary!,{recursive:true,force:true});}
    },
   };
  }catch(error){dispose();return refuse(checkoutFenceTextV1("probe",String((error as Error)?.message??error)));}
 };
 return Object.freeze({...inner,get properties(){return inner.properties;},begin});
}

/** 🕳️ The answer of a run that cannot be judged here: the typed unmet answer every requester reads (it asks another machine or runs the file itself) instead of a failed test. An answer that names no origin and cut stays as it is. */
export function checkoutFenceUnjudgedV1<Streams extends Readonly<{exitCode:number;stdout:Uint8Array;stderr:Uint8Array}>>(answer:Streams):Streams{
 let named:{origin?:unknown;cut?:unknown};
 try{named=JSON.parse(new TextDecoder().decode(answer.stdout));}catch{return answer;}
 if(typeof named?.origin!=="string"||typeof named.cut!=="object")return answer;
 const text=schema.texts["own-sandbox"];
 return{...answer,exitCode:0,stdout:new TextEncoder().encode(JSON.stringify({version:1,origin:named.origin,cut:named.cut,unmet:[P.unjudged],message:{en:text.en,de:text.de}}))};
}

