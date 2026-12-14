import {isAbsolute,join,relative,resolve,sep} from "node:path";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../🔒️leases/🎛️control/🟦️.ts";
import {isRepoErrorV1} from "../../../../../🏗️build/🗣️language/🚨️error/🟦️.ts";
import {cargoSourceDiscoveryProbeV1,type CargoSourceDiscoveryProbeV1} from "../🔎️probes/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 📋️ Captures selected authored Cargo paths without claiming complete compiler input coverage. */
export async function captureCargoAuthoredObservationsV1(selection:Readonly<{root:string;workspace:string;cwd:string;manifests:readonly string[];args:readonly string[]}>,control:ResourceLeaseControl,read:(path:string,maximumBytes:number)=>Promise<Uint8Array|null>):Promise<Readonly<{portable:boolean;probes:readonly CargoSourceDiscoveryProbeV1[]}>>{
 checkResourceLeaseControl(control);
 const root=resolve(selection.root),workspace=resolve(selection.workspace),cwd=resolve(selection.cwd);
 if(!isAbsolute(selection.root)||root!==selection.root||!isAbsolute(selection.workspace)||workspace!==selection.workspace||!isAbsolute(selection.cwd)||cwd!==selection.cwd)throw Error("Canonical authored Cargo roots required");
 const paths=new Set<string>(),add=(path:string)=>{if(paths.size>=schema.properties.maximumPaths.const&&!paths.has(path))throw Error("Authored Cargo observation budget exceeded");paths.add(path);};
 add(join(workspace,"Cargo.toml"));add(join(workspace,"Cargo.lock"));for(const manifest of selection.manifests){if(!isAbsolute(manifest)||resolve(manifest)!==manifest)throw Error("Canonical selected Cargo manifest required");add(manifest);}
 for(let index=0;index<selection.args.length;index++){
  const arg=selection.args[index]!;if(arg==="--")break;
  const config=arg==="--config"?selection.args[++index]:arg.startsWith("--config=")?arg.slice(9):undefined;
  if(arg==="--config"&&config===undefined)throw Error("Cargo config value required");
  if(config!==undefined&&!config.includes("=")){if(!config)throw Error("Cargo config path required");add(resolve(cwd,config));}
 }
 let portable=true;const probes:CargoSourceDiscoveryProbeV1[]=[];
 for(const path of [...paths].sort()){
  checkResourceLeaseControl(control);const distance=relative(root,path);
  if(!distance||distance===".."||distance.startsWith(".."+sep)||isAbsolute(distance)){portable=false;continue;}
  let bytes:Uint8Array|null;
  try{bytes=await read(path,schema.properties.maximumBytes.const);}catch(error){if(isRepoErrorV1(error)&&error.key==="process.source.read-bytes-exceeded"){portable=false;continue;}throw error;}
  probes.push(cargoSourceDiscoveryProbeV1(path,bytes));
  if(probes.length%128===0){await control.publish({resource:"cargo:authored-observations:"+JSON.stringify({paths:probes.length,total:paths.size}),mode:"shared",elapsedMs:0});await control.yieldContinuation();}
 }
 checkResourceLeaseControl(control);return Object.freeze({portable,probes:Object.freeze(probes)});
}
