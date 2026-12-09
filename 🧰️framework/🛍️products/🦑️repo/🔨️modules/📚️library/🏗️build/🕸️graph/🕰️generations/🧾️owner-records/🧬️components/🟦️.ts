import {join} from "node:path";
import {graphReadCodeWatchV1} from "../../../🪪️read-identity/🟦️.ts";
import {IMPLEMENTATION_COMPONENTS_V1,type ComponentVectorV1} from "./🟨️.mjs";
import { refuseBuildV1 } from "../../../../📖️texts/🟦️.ts";

const cp=(a:string,b:string)=>a<b?-1:a>b?1:0;

/** 🧬️ One watch per declared component over the import closure of its entries: `vector()` reads the digest of every component now, `files(component)` lists the files of its closure (to prove a declared entry resolves). The folders of `excluded` are the services around a read and are not part of any component. */
export function createComponentWatchesV1(ports:{library:string;excluded?:readonly string[];components?:Readonly<Record<string,readonly string[]>>}){
 const components=ports.components??IMPLEMENTATION_COMPONENTS_V1.components,excluded=ports.excluded??[],watches=new Map(Object.keys(components).sort(cp).map(name=>[name,graphReadCodeWatchV1({library:ports.library,scope:{entries:components[name]!,excluded}})]));
 return Object.freeze({
  vector():ComponentVectorV1{return Object.freeze(Object.fromEntries([...watches].map(([name,watch])=>[name,watch.closure().digest])));},
  files(component:string):string[]{const watch=watches.get(component);if(!watch)throw refuseBuildV1("invalid","graph.declared-component-required",{component:String(component)});return[...watch.closure().files.keys()].sort(cp);},
  entries:(component:string)=>(components[component]??[]).map(entry=>join(ports.library,entry)),
 });
}
