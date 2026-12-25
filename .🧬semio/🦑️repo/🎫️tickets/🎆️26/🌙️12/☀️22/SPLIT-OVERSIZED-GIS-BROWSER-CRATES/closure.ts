/** 🕸️ Resolves the workspace crates and features the GIS browser playgrounds compile, from the manifests alone (no Cargo): the wasm renderer and the GIS
 * component for the browser target, build scripts and procedural macros for the host.
 * @see https://doc.rust-lang.org/cargo/reference/resolver.html#feature-resolver-version-2 */
import {existsSync,readFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
const {rustCfgMatchesV1}=await import(resolve(import.meta.dirname,"../../../../../../..","🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
export const roots=["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📦️packages/🦀️rust","🌎️hub/🧩️compositions/🌍️gis/🧩️component/📦️packages/🦀️rust","🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌍️browser-worker/📦️packages/🦀️rust","🧰️framework/🔨️modules/🗺️surface/📦️packages/🦀️rust"];
export type Closure=Map<string,{wasm32?:string[];host?:string[]}>;
export function gisClosure(root:string,live:(path:string)=>string,targets:Record<"wasm32"|"host",string[]>):Closure{
 const manifests=new Map<string,any>(),load=(path:string)=>{let value=manifests.get(path);if(!value)manifests.set(path,value=Bun.TOML.parse(readFileSync(live(path),"utf8")));return value;};
 const workspaceOf=(path:string,manifest:any)=>{if(manifest.workspace)return path;if(manifest.package?.workspace)return resolve(dirname(path),manifest.package.workspace,"Cargo.toml");for(let at=dirname(dirname(path));at.startsWith(root);at=dirname(at)){const file=join(at,"Cargo.toml");if(existsSync(live(file))&&load(file).workspace)return file;}return join(root,"Cargo.toml");};
 const seen=new Map<string,Set<string>>(),wanted=new Map<string,Map<string,Set<string>>>();
 const visit=(path:string,target:"wasm32"|"host",request:string[]):void=>{
  const manifest=load(path);if(manifest.lib?.["proc-macro"])target="host";
  const key=target+" "+path,features=seen.get(key)??new Set<string>(),first=!seen.has(key),before=features.size,table=manifest.features??{};seen.set(key,features);
  const enabled=wanted.get(key)??new Map<string,Set<string>>();wanted.set(key,enabled);const extra=(name:string)=>{let set=enabled.get(name);if(!set)enabled.set(name,set=new Set());return set;};
  const weak:[string,string][]=[];
  const enable=(feature:string):void=>{if(feature.startsWith("dep:")){extra(feature.slice(4));return;}const slash=feature.indexOf("/");if(slash>=0){const name=feature.slice(0,slash),sub=feature.slice(slash+1);if(name.endsWith("?")){weak.push([name.slice(0,-1),sub]);return;}extra(name).add(sub);return;}if(!(feature in table)){if(feature!=="default")extra(feature);return;}if(features.has(feature))return;features.add(feature);table[feature].forEach(enable);};
  const sizes=()=>[...enabled].map(([name,set])=>name+set.size).join();const was=sizes();
  for(const name of [...features])table[name]?.forEach(enable);
  request.forEach(enable);for(const [name,sub] of weak)if(enabled.has(name))enabled.get(name)!.add(sub);
  if(!first&&features.size===before&&sizes()===was)return;
  const workspace=workspaceOf(path,manifest);
  const follow=(dependencies:any,next:"wasm32"|"host")=>{for(const [name,raw] of Object.entries(dependencies??{}) as [string,any][]){
   const inherited=raw?.workspace?load(workspace).workspace?.dependencies?.[name]:undefined,row=typeof raw==="string"?{}:raw,base=typeof inherited==="string"?{}:inherited??{};
   const location=row.path?resolve(dirname(path),row.path):base.path?resolve(dirname(workspace),base.path):undefined;
   if(!location||row.optional&&!enabled.has(name))continue;
   const defaults=(row["default-features"]??base["default-features"]??true)?["default"]:[];
   visit(join(location,"Cargo.toml"),next,[...defaults,...(base.features??[]),...(row.features??[]),...(enabled.get(name)??[])]);
  }};
  follow(manifest.dependencies,target);
  for(const [condition,table] of Object.entries(manifest.target??{}) as [string,any][]){const predicate=condition.match(/^cfg\((.*)\)$/su)?.[1];if(predicate?rustCfgMatchesV1(predicate,targets[target].map(line=>line.replace(/=(".*")$/u,(_,quoted)=>"="+JSON.parse(quoted)))):condition==="wasm32-unknown-unknown"&&target==="wasm32")follow(table.dependencies,target);}
  follow(manifest["build-dependencies"],"host");
 };
 for(const base of roots)visit(join(root,base,"Cargo.toml"),"wasm32",["default"]);
 const closure:Closure=new Map();
 for(const [key,features] of seen){const at=key.indexOf(" "),path=key.slice(at+1);closure.set(path,{...closure.get(path),[key.slice(0,at)]:[...features]});}
 return closure;
}
