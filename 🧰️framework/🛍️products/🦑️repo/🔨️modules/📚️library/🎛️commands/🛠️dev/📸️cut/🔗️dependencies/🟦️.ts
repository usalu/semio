import generatedDependencySchema from "../../../../🏗️build/🚉️land/🪟️overlay/🧬️schema/🔣️.json" with {type:"json"};
import {existsSync,readdirSync,realpathSync,statSync} from "node:fs";
import {isAbsolute,join,relative,resolve,sep} from "node:path";
import schema from "../🪟️overlay/🧬️schema/🔣️.json" with {type:"json"};
import { refuseDevV1 } from "../../📖️texts/🟦️.ts";

/** 📏️ Bounds every package link before a binder creates any destination. */
export function requireBoundedWorkspaceBindingPathsV1(workspace:string,overlay:string,signal?:AbortSignal):void{
 const policy=schema.definitions.Policy.const;let checked=0;
 const bound=(path:string)=>{signal?.throwIfAborted();if(++checked>policy.maximumBindings||path.length>policy.maximumPathCharacters)throw refuseDevV1("invalid","cut.workspace-dependency-binding-exceeds-256-characters-or");};
 const scan=(folder:string)=>{const source=join(workspace,folder,"node_modules"),target=join(overlay,folder,"node_modules");if(!existsSync(source))return;bound(target);for(const entry of readdirSync(source,{withFileTypes:true})){if(generatedDependencySchema.definitions.GeneratedDependencyCache.enum.includes(entry.name))continue;const from=join(source,entry.name),to=join(target,entry.name);bound(to);if(entry.name.startsWith("@")&&statSync(from).isDirectory())for(const name of readdirSync(from))bound(join(to,name));}};
 scan("");for(const entry of readdirSync(overlay,{withFileTypes:true}))if(entry.isDirectory()&&entry.name!=="node_modules")scan(entry.name);
}

/** 🔗️ Refuses dependency links that resolve a workspace package outside the copied source overlay. */
export function requirePinnedWorkspaceBindingsV1(workspace:string,overlay:string,externalRoot?:string):void{
 const live=realpathSync(workspace),held=realpathSync(overlay),external=externalRoot===undefined?undefined:realpathSync(externalRoot);let checked=0;
 const inside=(root:string,path:string):string|undefined=>{const part=relative(root,path);return part!==""&&!part.startsWith(".."+sep)&&part!==".."&&!isAbsolute(part)?part:undefined;};
 const check=(from:string,to:string):void=>{
  if(++checked>schema.definitions.Policy.const.maximumBindings)throw refuseDevV1("invalid","cut.bounded-workspace-dependency-inventory-required");
  const source=realpathSync(from),part=inside(live,source);
  if(part===undefined||["node_modules",".cache"].includes(part.split(sep)[0]!)){if(external!==undefined&&(!existsSync(to)||inside(external,realpathSync(to))===undefined))throw refuseDevV1("failed","cut.external-dependency-escapes-owned-materialization");return;}
  const expected=join(held,part);
  if(!existsSync(expected)||!existsSync(to))throw refuseDevV1("failed","cut.captured-workspace-package-is-missing",{part:String(part)});
  const expectedReal=realpathSync(expected),actual=realpathSync(to);
  if(inside(held,expectedReal)===undefined||actual!==expectedReal)throw refuseDevV1("failed","cut.workspace-dependency-escapes-captured-overlay",{part:String(part)});
 };
 const scan=(folder:string):void=>{
  const source=join(live,folder,"node_modules"),target=join(held,folder,"node_modules");
  if(!existsSync(source))return;
  for(const entry of readdirSync(source,{withFileTypes:true})){
   if(generatedDependencySchema.definitions.GeneratedDependencyCache.enum.includes(entry.name))continue;
   const from=join(source,entry.name),to=join(target,entry.name);
   if(entry.name.startsWith("@")&&statSync(from).isDirectory())for(const name of readdirSync(from))check(join(from,name),join(to,name));
   else check(from,to);
  }
 };
 scan("");
 for(const entry of readdirSync(held,{withFileTypes:true}))if(entry.isDirectory()&&entry.name!=="node_modules")scan(entry.name);
 if(resolve(workspace)===resolve(overlay))throw refuseDevV1("invalid","cut.distinct-captured-overlay-required");
}
