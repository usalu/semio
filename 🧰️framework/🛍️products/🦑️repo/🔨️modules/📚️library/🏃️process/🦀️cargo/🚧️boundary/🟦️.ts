import {join,relative,resolve} from "node:path";
import boundary from "../../../🏗️build/🚧️limits/🚧️boundary/🔣️.json" with {type:"json"};
import {cargoPackageSelectionsNearV1} from "../../../🗂️workspaces/🦀️cargo/🟦️.ts";
import {limitsAdmitCratesV1,limitsReadCrateV1,type LimitsCratePortsV1,type LimitsCrateV1,type LimitsEntryV1} from "../../../🏗️build/🚧️limits/🦀️crates/🟦️.ts";

/** 🧭️ The Cargo verbs that compile Rust source and so meet the source boundary, from the boundary policy the native verb reads too.
 * @see ../../../🏗️build/🚧️limits/🚧️boundary/🧬️schema/🔣️.json */
export const cargoBoundaryVerbsV1:readonly string[]=boundary.verbs;

/** 🚦️ What the policy does with a crate over its boundary: `refuse` stops the command, `report` describes the crate and lets the command go on. */
export const cargoBoundaryEnforcementV1:"refuse"|"report"=boundary.enforcement as "refuse"|"report";

/** 🎯️ The packages a Cargo command names with `-p <name>`, `-p<name>`, `--package <name>` or `--package=<name>`, in order. */
export function cargoSelectedPackageNamesV1(args:readonly string[]):readonly string[]{
 const names:string[]=[];
 for(const [at,arg] of args.entries()){
  if(arg==="--")break;
  if(arg==="-p"||arg==="--package"){const next=args[at+1];if(next!==undefined)names.push(next);}
  else if(arg.startsWith("--package="))names.push(arg.slice(10));
  else if(arg.startsWith("-p")&&arg.length>2&&!arg.startsWith("--"))names.push(arg.slice(2));
 }
 return names;
}

/** 🧱️ The compilation entries a Cargo command builds: library, binaries and build script for every compiling verb, the test harnesses for `test` and `--tests`, examples and benches for their flags, everything for `--all-targets`. */
export function cargoBoundaryKindsV1(args:readonly string[]):readonly LimitsEntryV1["kind"][]{
 const flags=new Set(args.slice(0,Math.max(0,args.indexOf("--")<0?args.length:args.indexOf("--")))),verb=args[0]??"",all=flags.has("--all-targets")||boundary.allTargetsVerbs.includes(verb),kinds:LimitsEntryV1["kind"][]=["lib","bin","build"];
 if(all||boundary.testVerbs.includes(verb)||flags.has("--tests"))kinds.push("lib-test","test");
 if(all||flags.has("--examples"))kinds.push("example");
 if(all||boundary.benchVerbs.includes(verb)||flags.has("--benches"))kinds.push("bench");
 return kinds;
}

/** 🦀️ The crates a Cargo command selects by name, or the package of the manifest it runs in when it names none; a workspace-wide command or one Cargo itself would refuse selects none, because Cargo reports that. */
export function cargoBoundaryCratesV1(workspace:string,args:readonly string[],cwd:string,ports:LimitsCratePortsV1={}):readonly LimitsCrateV1[]{
 const flag=args.findIndex(arg=>arg==="--manifest-path"||arg.startsWith("--manifest-path=")),manifest=flag<0?join(cwd,"Cargo.toml"):resolve(cwd,args[flag]!.startsWith("--manifest-path=")?args[flag]!.slice(16):args[flag+1]??""),names=cargoSelectedPackageNamesV1(args);
 const manifests:string[]=[];
 try{
  if(names.length)for(const row of cargoPackageSelectionsNearV1(workspace,manifest,names))manifests.push(row.manifest);
  else manifests.push(relative(workspace,manifest));
 }catch{return [];}
 const crates:LimitsCrateV1[]=[];
 for(const path of [...new Set(manifests)]){
  const crate=limitsReadCrateV1(workspace,path.split("\\").join("/"),ports);
  if(crate!==undefined)crates.push(crate);
 }
 return crates;
}

/** 🚧️ Refuses before the compiler is dispatched what the install flight would refuse after twelve minutes: a selected crate whose authored Rust exceeds its source boundary (files, bytes, active lines) or whose embedded data exceeds the closure ceiling. It measures the manifest closure with the admission's own counter, so both say the same bilingual refusal; pressure above the admission's warning share is reported through `warn`. Commands that compile nothing pass untouched. The enforcement of the boundary policy decides whether a crate over its boundary is refused or only reported.
 * @see ../../../🏗️build/🚧️limits/🦀️crates/🟦️.ts */
export async function admitCargoBoundaryEarlyV1(workspace:string,args:readonly string[],cwd:string,ports:LimitsCratePortsV1&Readonly<{warn?:(line:string)=>void;enforcement?:"refuse"|"report"}>={}):Promise<void>{
 if(!cargoBoundaryVerbsV1.includes(args[0]??""))return;
 const crates=cargoBoundaryCratesV1(workspace,args,cwd,ports),report=(ports.enforcement??cargoBoundaryEnforcementV1)==="report";
 await limitsAdmitCratesV1(workspace,crates,{...ports,kinds:ports.kinds??cargoBoundaryKindsV1(args),verb:args[0],report:report?line=>(ports.warn??(text=>process.stderr.write(text+"\n")))(line):undefined});
}
