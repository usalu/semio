import{mkdirSync,writeFileSync}from"node:fs";
import{basename,dirname,isAbsolute,join,relative,sep}from"node:path";
import{compileJsonSchemaSubset}from"../../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{repositoryCachePartitionRootV1}from"../../../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
import{repositoryCompilerLayoutV1}from"../../../../../../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📍️layout/🟦️.ts";
import{unitCacheRootV1}from"../../../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts";
import{UNIT_CACHE_POLICY_V1}from"../../../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🟦️.ts";
import{lanePathsV1}from"../../../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts";
import{carriedToolPathsV1,carriedToolTextV1,type BothV1,type CarriedToolPlanV1,type CarriedToolV1}from"../🟦️.ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};

/** 🗺️ Where a carried build ran: the compiler store that holds its lanes and its Cargo home, the folder Cargo was started in, and who names the toolchain of that folder. */
export type CarriedPlaceV1=Readonly<{store:string;cwd:string;toolchain?:(cwd:string)=>string}>;
/** 📣️ One `compiler-artifact` message of Cargo, as far as it is read here. */
export type CarriedUnitMessageV1=Readonly<{package_id:string;manifest_path:string;target:Readonly<{name:string;kind:readonly string[];src_path:string}>;filenames:readonly string[];fresh:boolean}>;
/** 🔨️ One `build-script-executed` message of Cargo, as far as it is read here. */
export type CarriedScriptMessageV1=Readonly<{package_id:string;out_dir:string}>;
/** 🔭️ What one compile was seen to read and write.
 * @see ../🧬️schema/🔣️.json */
export type CarriedObservationV1=Readonly<{version:1;package:string;target:string;configuration:string;toolchain?:string;component:Readonly<{name:string;sha256:string;bytes:number}>;sourceTreeDigest:string;provenanceSha256:string;observed:Readonly<{units:number;fresh:number;started:number;buildScriptRuns:number}>}>;

const document=compileJsonSchemaSubset({$ref:"#/definitions/Observation"},schema as never);

/** 🙅️ Why a compile cannot be observed, in English and German. */
export class CarriedUnobservedV1 extends Error{
 readonly detail:BothV1;
 constructor(...words:Parameters<typeof carriedToolTextV1>){const detail=carriedToolTextV1(...words);super(detail.en);this.detail=detail;}
}

/** 📬️ The units and build-script runs of one complete report of Cargo: every line readable, a successful end, and a run for every build script that is a unit of the build. Cargo reports a unit it did not have to build in the same way, with `fresh`. Pure.
 * @see https://doc.rust-lang.org/cargo/reference/external-tools.html#json-messages */
export function carriedCargoReportV1(stdout:string):Readonly<{units:readonly CarriedUnitMessageV1[];scripts:readonly CarriedScriptMessageV1[]}>{
 const units:CarriedUnitMessageV1[]=[],scripts:CarriedScriptMessageV1[]=[];
 let ended=false;
 for(const[index,line]of stdout.split("\n").entries()){
  if(!line.startsWith("{"))continue;
  let message;
  try{message=JSON.parse(line);}catch{throw new CarriedUnobservedV1("messageLine",{line:index+1});}
  if(message.reason==="compiler-artifact")units.push(message);
  else if(message.reason==="build-script-executed")scripts.push(message);
  else if(message.reason==="build-finished")ended=message.success===true;
 }
 if(!ended||units.length===0)throw new CarriedUnobservedV1("messagesEnd");
 const ran=new Set(scripts.map(row=>row.package_id)),silent=units.find(unit=>unit.target.kind.includes("custom-build")&&!ran.has(unit.package_id));
 if(silent!==undefined)throw new CarriedUnobservedV1("buildScript",{package:silent.package_id});
 return{units,scripts};
}

const within=(root:string,path:string):boolean=>{const tail=relative(root,path);return tail!==""&&!isAbsolute(tail)&&tail.split(sep)[0]!=="..";};

/** 🛤️ The build folder of the lane that holds every output of a build, and the Cargo home that holds every registry package of it; an output or a package elsewhere is a refusal, because its path would enter the digests as a path of this machine. */
export function carriedBuildPlaceV1(store:string,artifact:string,report:ReturnType<typeof carriedCargoReportV1>,configuration:string):Readonly<{build:string;cargoHome:string}>{
 const units=unitCacheRootV1(store),lanes=join(units,UNIT_CACHE_POLICY_V1.layout.lanes);
 if(!within(lanes,artifact))throw new CarriedUnobservedV1("place",{path:artifact});
 const build=lanePathsV1(units,relative(lanes,artifact).split(sep)[0]!).build,cargoHome=repositoryCompilerLayoutV1(store,configuration).homeDirectory;
 const stray=[...report.units.flatMap(unit=>unit.filenames),...report.scripts.map(run=>run.out_dir)].find(path=>!within(build,path))??report.units.find(unit=>unit.package_id.startsWith("registry+")&&!within(cargoHome,unit.manifest_path))?.manifest_path;
 if(stray!==undefined)throw new CarriedUnobservedV1("place",{path:stray});
 return{build,cargoHome};
}

/** 🔭️ Observes the one compile of a job while its lane stands and writes the file that comes home, or answers why there is none; it never guesses and it never ends the job. The inputs of every unit Cargo reported are read, whether the unit was compiled here or restored: both leave their source list beside their output. The digests are those of the functions that make a component receipt. The arguments handed on are the words of the build, with the profile folder its component lies in, which is where the function looks for source lists.
 * @see ../../../../../../../../../../💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🟦️.ts
 * @see ./🧪️tests/🟦️.test.ts */
export async function observeCarriedComponentV1(input:Readonly<{plan:CarriedToolPlanV1;component:Readonly<{name:string;sha256:string;bytes:number}>;messages:string;limits:NonNullable<CarriedToolV1["observation"]>;signal:AbortSignal;place?:CarriedPlaceV1;now?:()=>number}>):Promise<BothV1|undefined>{
 const{plan,component,limits,signal}=input,now=input.now??(()=>performance.now()),began=now(),remaining=():number=>limits.seconds*1000-(now()-began),builtAtMs=Date.now(),name=plan.component.packages[0]!,paths=carriedToolPathsV1(plan.work);
 try{
  const report=carriedCargoReportV1(input.messages),place=input.place??{store:repositoryCachePartitionRootV1(process.cwd(),"rust"),cwd:process.cwd()};
  const artifact=report.units.flatMap(unit=>unit.filenames).find(file=>basename(file)===component.name&&basename(dirname(dirname(file)))===plan.component.target);
  if(artifact===undefined)throw new CarriedUnobservedV1("changed");
  const{build,cargoHome}=carriedBuildPlaceV1(place.store,artifact,report,plan.component.configuration);
  const[{cargoProvenancePhysicalControlV1,writeCompletedCargoInvocationProvenanceV1},{CurrentPhysicalOwnerV1},{componentProvenanceDigestsV1,rustToolchainIdentityV1}]=await Promise.all([import("../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🟦️.ts"),import("../../../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️current/🟦️.ts"),import("../../../../../../../../../../💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🟦️.ts")]);
  const words=plan.component.words.slice(plan.component.words.indexOf("--")+1),manifest=words[words.indexOf("--manifest-path")+1]!;
  const physical=()=>new CurrentPhysicalOwnerV1(place.cwd,cargoProvenancePhysicalControlV1({cancelled:()=>signal.aborted,remainingMs:remaining,onProgress:()=>{}}));
  const seen=await writeCompletedCargoInvocationProvenanceV1(join(paths.provenance,"receipt.json"),{manifest,cwd:place.cwd,command:"cargo",args:[...words,"--profile",basename(dirname(artifact))],buildDirectory:build,builtAtMs,status:0,cancelled:false,units:report.units.map(message=>({message,evidence:{version:1,kind:"discovery",paths:[],producer:null}})),buildScripts:report.scripts},new Map(),cargoHome,physical,{signal});
  for(const unit of seen.units){
   const{name:target,kind}=(unit.message as unknown as CarriedUnitMessageV1).target,said=`${target} (${kind.join(",")})`,blind=unit.inputs.find(row=>row.sha256===null);
   if(unit.depInfo.length===0||unit.inputs.length===0||unit.depInfo.some(row=>row.baseDirectory===null))throw new CarriedUnobservedV1("sources",{unit:said});
   if(blind!==undefined)throw new CarriedUnobservedV1("input",{unit:said,path:blind.path});
  }
  if(!seen.units.some(unit=>unit.artifacts.some(row=>row.path===artifact&&row.sha256===component.sha256)))throw new CarriedUnobservedV1("changed");
  const digests=componentProvenanceDigestsV1(seen,{repository:plan.tree,build,cargoHome}),fresh=report.units.filter(unit=>unit.fresh).length;
  let toolchain:string|undefined;
  try{toolchain=(place.toolchain??rustToolchainIdentityV1)(place.cwd);}catch{}
  const value:CarriedObservationV1={version:1,package:name,target:plan.component.target,configuration:plan.component.configuration,...toolchain===undefined?{}:{toolchain},component:{name:component.name,sha256:component.sha256,bytes:component.bytes},...digests,observed:{units:seen.units.length,fresh,started:seen.units.length-fresh,buildScriptRuns:report.scripts.length}};
  const problems=document.validate(value),file=paths.observed(name),text=`${JSON.stringify(value,null,2)}\n`,bytes=Buffer.byteLength(text);
  if(problems.length>0)throw Error(problems.join("; "));
  if(bytes>limits.bytes)throw new CarriedUnobservedV1("large",{name:limits.as,bytes,maximum:limits.bytes});
  if(remaining()<=0)throw new CarriedUnobservedV1("time",{seconds:limits.seconds});
  mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);
  return undefined;
 }catch(error){
  if(error instanceof CarriedUnobservedV1)return error.detail;
  return remaining()<=0?carriedToolTextV1("time",{seconds:limits.seconds}):carriedToolTextV1("refused",{detail:String((error as Error)?.message??error).slice(0,300)});
 }
}
