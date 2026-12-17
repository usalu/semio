import {createHash} from "node:crypto";
import {lstatSync,readFileSync} from "node:fs";
import {dirname,isAbsolute,join,resolve} from "node:path";
import {captureOwnedCommandResultV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {advanceScriptInvocation,readIssuedScriptProcessEnvelopeV1,requireIssuedResourceControlInvocationV1,withRequestedIssuedResourceControlV1,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {requireCheckoutExtentV1,withExistingCheckoutExtentV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {registeredToolExecutableV1} from "../../../../../../../🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts";
import {compileJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {canonicalGoLayoutFromTaxonomyV1,type CanonicalGoLayout} from "../../../🔍️discovery/🐹️go-layout/🟦️.ts";
import {resolveWorkspaceTaxonomyAuthority} from "../../../🔍️discovery/🧭️workspace-taxonomy-locator/🟦️.ts";
import schema from "../../../🏗️build/🧩️units/🐹️go/🪆️suite-port/🔣️.json" with {type:"json"};
import type {CanonicalGoPlan} from "../🟦️.ts";

const policy=schema.definitions.Worker.const,validate=compileJsonSchemaSubset({...schema,$ref:"#/definitions/Reply"});
const modulePath=policy.module,owner=modulePath.split("/").slice(0,-2).join("/"),ownerTests=owner+"/🧪️tests";
const invalid=()=>Error("Invalid owned Go suite result / Ungültiges Ergebnis der zugewiesenen Go-Testsuite");
const inside=(path:string,root:string)=>path.startsWith(root+"/");
const coordinate=(path:string)=>path.length<=256&&path.split("/").every(part=>part!==""&&part!=="."&&!part.endsWith(".")&&!part.endsWith(" ")&&!/[\x00-\x1f\x7f\\:<>|"*?]/u.test(part));
const identity=(path:string)=>path.normalize("NFC").toLowerCase();
const ordered=(pairs:readonly (readonly [string,string])[])=>Object.fromEntries([...pairs].sort(([a],[b])=>a.localeCompare(b)));
type Binding={holder:string;task:string;module:string;sourceDigest:string;layoutDigest:string};
type Reply={binding:Binding;packages:string[];sourceReplacements:[string,string][];testReplacements:[string,string][]};

function layoutDigest(layout:CanonicalGoLayout):string{
 const fields=Object.entries(layout).sort(([a],[b])=>a<b?-1:Number(a>b));
 return createHash("sha256").update(JSON.stringify(Object.fromEntries(fields))).digest("hex");
}

function checkedPlan(answer:unknown,binding:Binding,root:string):CanonicalGoPlan{
 if(validate.validate(answer).length)throw invalid();
 const reply=answer as Reply;
 for(const [key,value] of Object.entries(binding))if(reply.binding[key as keyof Binding]!==value)throw invalid();
 const samePackage=new Set<string>();
 for(const name of reply.packages){
  const key=identity(name);
  if(name!=="."&&(!coordinate(name.slice(2))||join(root,modulePath,name.slice(2)).length>256)||samePackage.has(key))throw invalid();
  samePackage.add(key);
 }
 const targets=new Set<string>();
 const rebase=(rows:readonly [string,string][],tests:boolean)=>rows.map(([target,source])=>{
  const key=identity(target),absolute=join(root,...target.split("/")),physical=join(root,...source.split("/"));
  if(!coordinate(target)||!coordinate(source)||!inside(target,modulePath)||!target.endsWith(".go")||target.endsWith("_test.go")!==tests
   ||!(inside(source,modulePath)||tests&&inside(source,ownerTests))||!source.endsWith(".go")||absolute.length>256||physical.length>256||targets.has(key))throw invalid();
  targets.add(key);
  return [absolute,physical] as const;
 });
 const sources=rebase(reply.sourceReplacements,false),tests=rebase(reply.testReplacements,true);
 return {packages:reply.packages,sourceReplacements:ordered(sources),testReplacements:ordered(tests),replacements:ordered([...sources,...tests])};
}

function requestedLauncher(invocation:ScriptInvocation,workspace:string){
 const caller=readIssuedScriptProcessEnvelopeV1(invocation).capabilities as {tool?:unknown;selection?:unknown;arguments?:unknown;originalRoot?:unknown};
 if(caller.tool!=="semio"||typeof caller.originalRoot!=="string"||caller.originalRoot===workspace||!Array.isArray(caller.selection))return;
 const [repo,command,task,option]=caller.selection;
 if(repo!=="repo"||command!=="run"||task!==policy.task||![3,4].includes(caller.selection.length)
    ||caller.selection.length===4&&option!=="--exclude-dependencies"||JSON.stringify(caller.arguments)!==JSON.stringify(caller.selection))return;
 const authority=readNativeCallerAuthorityV1(caller);
 if(authority.repositoryRoot!==workspace||authority.sourceRoot!==workspace||authority.codeRoot!==workspace)return;
 return {authority,selection:caller.selection as string[]};
}

/** 🪪️ Lends the exact issued launcher checkout until the unchanged Go runner settles. */
export async function withNativeLauncherGoSuiteV1(workspace:string,moduleRoot:string,args:readonly string[],invocation:ScriptInvocation,control:ResourceLeaseControl,environment:Readonly<NodeJS.ProcessEnv>,body:(plan:CanonicalGoPlan)=>Promise<void>):Promise<boolean>{
 requireIssuedResourceControlInvocationV1(control,invocation);
 checkResourceLeaseControl(control);
 const executable=process.env[policy.environment],marker=process.env.SEMIO_SOURCE_SNAPSHOT;
 const buildSource=marker!==undefined&&/^sha256:[a-f0-9]{64}$/u.test(marker),digest=process.env.SEMIO_SOURCE_SNAPSHOT_DIGEST??marker;
 const checkoutSource=digest!==undefined&&/^[a-f0-9]{64}$/u.test(digest);
 if(!executable||!isAbsolute(executable)||!buildSource&&!checkoutSource||process.env.SEMIO_TOOL_GUARD==="off"
  ||moduleRoot!==join(workspace,...modulePath.split("/"))||resolve(process.cwd())!==moduleRoot
  ||environment.GOWORK!==undefined&&environment.GOWORK!==""&&environment.GOWORK!=="auto"
  ||environment.GOFLAGS||environment.GOENV!==undefined&&environment.GOENV!==""&&environment.GOENV!=="off"
  ||args.some(arg=>/^-{1,2}(?:C|overlay|modfile|exec|toolexec)(?:=|$)/u.test(arg)))return false;
 const original=requestedLauncher(invocation,workspace);
 if(!original)return false;
 const {authority}=original;
 try{if(registeredToolExecutableV1("repo",authority.originalRoot)!==executable)return false;}
 catch(error){if((error as {code?:string}).code==="tool-missing")return false;throw error;}

 const workspaceFiles=["go.work","go.work.sum"],shadowed=workspaceFiles.map(file=>join(moduleRoot,file));
 const ancestors:string[]=[];
 for(let name=dirname(modulePath).replaceAll("\\","/");name!==".";name=dirname(name).replaceAll("\\","/"))ancestors.push(name);
 const shadowControls=ancestors.flatMap(parent=>workspaceFiles.map(file=>parent+"/"+file));
 shadowed.push(...shadowControls.map(path=>join(workspace,...path.split("/"))));
 const selection={version:1,entries:[
  {path:modulePath,kind:"directory",required:true},
  {path:ownerTests,kind:"directory",required:false},
  {path:"📋️project.json",kind:"file",required:true},
  {path:policy.taxonomy,kind:"file",required:true},
  {path:"go.work",kind:"file",required:true},
  ...["go.work.sum",...shadowControls].map(path=>({path,kind:"file",required:false} as const)),
 ]} as const;
 const shadowsPresent=()=>shadowed.some(path=>lstatSync(path,{throwIfNoEntry:false})!==undefined);
 const invoke=async(holder:string,sourceDigest:string,recheck:()=>Promise<unknown>)=>{
  if(shadowsPresent())return false;
  const taxonomy=resolveWorkspaceTaxonomyAuthority(workspace);
  if(taxonomy.relativePath!==policy.taxonomy)return false;
  const layout=canonicalGoLayoutFromTaxonomyV1(JSON.parse(readFileSync(taxonomy.taxonomyPath,"utf8")));
  if(layout.testsDirectory!=="🧪️tests"||layout.packagesDirectory!=="📦️packages"||layout.languageDirectory!=="🐹️go")return false;
  const binding:Binding={holder,task:policy.task,module:modulePath,sourceDigest,layoutDigest:layoutDigest(layout)};
  const input=Buffer.from(JSON.stringify({version:1,operation:"go-suite",binding,layout}));
  if(input.length>policy.maximumRequestBytes)return false;
  const ceiling=Math.min(policy.maximumElapsedMilliseconds,authority.child.maximumElapsedMilliseconds);
  if(ceiling<1||authority.transport.maximumBytes<1||authority.transport.maximumLines<1)return false;
  const reply=await withRequestedIssuedResourceControlV1(control,ceiling,phase=>captureOwnedCommandResultV1(executable,[policy.argument],workspace,{
   control:phase,env:{[policy.environment]:executable},input:{version:1,base64:input.toString("base64")},
   output:{maximumBytes:Math.min(policy.maximumOutputBytes,authority.transport.maximumBytes),maximumLines:1},
  }));
  checkResourceLeaseControl(control);
  if(reply.signal===null&&!reply.stdout&&!reply.stderr){
   if(reply.status===policy.unavailable)return false;
   if(reply.status===policy.cancelled)throw Error("Go suite planning cancelled / Go-Testsuite-Planung abgebrochen");
  }
  if(reply.status!==0||reply.signal!==null||reply.stderr||!reply.stdout)throw invalid();
  const plan=checkedPlan(JSON.parse(reply.stdout),binding,workspace);
  if(!await recheck())throw invalid();
  if(shadowsPresent())throw invalid();
  checkResourceLeaseControl(control);
  await advanceScriptInvocation(invocation,"go:native-suite-plan","running");
  checkResourceLeaseControl(control);
  await body(plan);
  return true;
 };
 if(buildSource){
  const {readSnapshotGoGrantV1,snapshotGoGrantEnvironmentV1}=await import("../../../🏗️build/📸️snapshot/🪪️go-grant/🟦️.ts");
  const token=process.env[snapshotGoGrantEnvironmentV1];
  const grant=token&&readSnapshotGoGrantV1(workspace,authority.originalRoot,marker,token,original.selection,control.signal);
  if(grant)return invoke(grant.holder,grant.digest,grant.verify);
 }
 if(!checkoutSource)return false;
 return await withExistingCheckoutExtentV1(authority.originalRoot,workspace,digest,selection,control.signal,extent=>invoke(extent.holder,extent.digest,()=>requireCheckoutExtentV1(extent)))??false;
}
