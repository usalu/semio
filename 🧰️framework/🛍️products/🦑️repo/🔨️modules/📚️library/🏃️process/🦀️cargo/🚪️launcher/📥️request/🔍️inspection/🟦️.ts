import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {readRepositoryCargoLaunchV1,type RepositoryCargoLaunchV1} from "../🟦️.ts";

const policy=schema.definitions.Selected.properties;
const portableManifest=(name:string):boolean=>name.length<=256&&name.split("/").at(-1)==="Cargo.toml"
 && !/[\\:\p{Cc}]/u.test(name)&&name.split("/").every(part=>part!==""&&part!=="."&&part!=="..");

/** 🔍 Selects only isolated Cargo metadata that cannot resolve dependencies or change a lock. */
export function isolatedCargoInspectionV1(request:RepositoryCargoLaunchV1):Readonly<{manifest:string}>|undefined{
 if(request.store!==policy.store.const||request.kind!=="resolve"||request.cargo[0]!==policy.verb.const)return;
 const seen=new Set<string>();
 let manifest="Cargo.toml";
 for(let index=1;index<request.cargo.length;index++){
  const argument=request.cargo[index]!,boundary=argument.indexOf("="),key=boundary<0?argument:argument.slice(0,boundary);
  if(seen.has(key))return;
  seen.add(key);
  if(key==="--manifest-path"||key==="--format-version"){
   const value=boundary<0?request.cargo[++index]:argument.slice(boundary+1);
   if(value===undefined)return;
   if(key==="--format-version"){if(value!==policy.format.const)return;}
   else{if(!portableManifest(value))return;manifest=value;}
  }else if(boundary>=0||!["--offline","--locked","--frozen","--no-deps"].includes(key))return;
 }
 if(!seen.has("--no-deps")||!seen.has("--format-version"))return;
 const frozen=seen.has("--frozen"),offline=seen.has("--offline"),locked=seen.has("--locked");
 if(frozen?offline||locked:!offline||!locked)return;
 return Object.freeze({manifest});
}

/** 🪪 Reuses the registered request parser before choosing an inspection booking. */
export function isolatedCargoInspectionArgumentsV1(args:readonly string[],environment:Readonly<Record<string,string|undefined>>):boolean{
 if(args[0]!=="cargo")return false;
 try{return isolatedCargoInspectionV1(readRepositoryCargoLaunchV1(args.slice(1),environment))!==undefined;}catch{return false;}
}
