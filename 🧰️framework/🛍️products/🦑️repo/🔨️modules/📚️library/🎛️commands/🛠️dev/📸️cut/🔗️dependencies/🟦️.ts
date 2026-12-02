import {existsSync,readdirSync,realpathSync,statSync} from "node:fs";
import {isAbsolute,join,relative,resolve,sep} from "node:path";

/** 🔗️ Refuses dependency links that resolve a workspace package outside the copied source overlay. */
export function requirePinnedWorkspaceBindingsV1(workspace:string,overlay:string):void{
 const live=realpathSync(workspace),held=realpathSync(overlay);let checked=0;
 const inside=(root:string,path:string):string|undefined=>{const part=relative(root,path);return part!==""&&!part.startsWith(".."+sep)&&part!==".."&&!isAbsolute(part)?part:undefined;};
 const check=(from:string,to:string):void=>{
  if(++checked>65536)throw Error("Bounded workspace dependency inventory required");
  const source=realpathSync(from),part=inside(live,source);
  if(part===undefined||["node_modules",".cache"].includes(part.split(sep)[0]!))return;
  const expected=join(held,part);
  if(!existsSync(expected)||!existsSync(to))throw Error("Captured workspace package is missing: "+part);
  const expectedReal=realpathSync(expected),actual=realpathSync(to);
  if(inside(held,expectedReal)===undefined||actual!==expectedReal)throw Error("Workspace dependency escapes captured overlay: "+part);
 };
 const scan=(folder:string):void=>{
  const source=join(live,folder,"node_modules"),target=join(held,folder,"node_modules");
  if(!existsSync(source))return;
  for(const entry of readdirSync(source,{withFileTypes:true})){
   const from=join(source,entry.name),to=join(target,entry.name);
   if(entry.name.startsWith("@")&&statSync(from).isDirectory())for(const name of readdirSync(from))check(join(from,name),join(to,name));
   else check(from,to);
  }
 };
 scan("");
 for(const entry of readdirSync(held,{withFileTypes:true}))if(entry.isDirectory()&&entry.name!=="node_modules")scan(entry.name);
 if(resolve(workspace)===resolve(overlay))throw Error("Distinct captured overlay required");
}
