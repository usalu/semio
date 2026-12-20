import{createHash}from"node:crypto";
import{readFileSync}from"node:fs";
import{join}from"node:path";
import{checkoutTestPathIsV1}from"../../🔬️checkout-test/📐️policy/🟦️.ts";
import{REMOTE_OPERATION_POLICY_V1 as policy,remotePinsWantedV1,type RemotePinV1}from"../📐️policy/🟦️.ts";

const REGISTRY_V1="📋️build-owners.json";

/** 📌️ The project a task selector names: the longest prefix of `project:target[:configuration]` that is an owner of the registry (project names may contain `:`), `undefined` when none is. Pure.
 * @see ./🧪️tests/🟦️.ts */
export function remotePinnedOwnerV1(selector:string,owners:ReadonlyMap<string,string>):string|undefined{
 for(let end=selector.length;end>0;end=selector.lastIndexOf(":",end-1))if(owners.has(selector.slice(0,end)))return selector.slice(0,end);
 return undefined;
}

/** 📌️ The content pins of a request: the owner registry and the project manifest of every task the operation names, each as path and sha256 of the requester's file. A worker whose replica holds the cut but another content of a pinned file refuses `base` instead of failing in its graph read on a stale manifest; the scheduler then tries the next worker. Operations the policy does not list, tasks that name no owner and unreadable files add no pin (the worker decides alone). Reads two small JSON files and hashes the manifests; never throws.
 * @see ../🧬️schema/🔣️.json `Request.pins`
 * @see ../🧪️tests/📌️pins/🟦️.ts */
export function remotePinsOfV1(root:string,operation:string,args:Readonly<Record<string,unknown>>,read:(path:string)=>Uint8Array=path=>readFileSync(path)):readonly RemotePinV1[]{
 if(!remotePinsWantedV1(operation))return[];
 const files=(policy.pins.workspaceFiles as Readonly<Record<string,readonly string[]>>)[operation];
 if(files!==undefined)return remoteWorkspacePinsOfV1(root,files,args,read);
 const selectors=[args.task].flat().filter((value):value is string=>typeof value==="string");
 if(selectors.length===0)return[];
 try{
  const registry=read(join(root,REGISTRY_V1)),owners=new Map<string,string>((JSON.parse(Buffer.from(registry).toString("utf8")).owners as {name:string;manifest:string}[]).map(owner=>[owner.name,owner.manifest])),pins=new Map<string,string>([[REGISTRY_V1,createHash("sha256").update(registry).digest("hex")]]);
  let named=false;
  for(const selector of selectors){
   const name=remotePinnedOwnerV1(selector,owners),manifest=name===undefined?undefined:owners.get(name);
   if(manifest!==undefined){named=true;pins.set(manifest,createHash("sha256").update(read(join(root,manifest))).digest("hex"));}
  }
  return !named||pins.size>policy.pins.maximum?[]:[...pins].map(([path,sha256])=>({path,sha256}));
 }catch{return[];}
}

/** 📌️ The pins of an operation that names one workspace directory (`args.workspace`, checkout relative): the declared files of that directory (`pins.workspaceFiles`), each as path and sha256 of the requester's file, so a worker builds exactly the manifest and lock of the requester. Nothing is pinned when the workspace is no checkout-relative path or one of the files cannot be read (the worker then decides alone); never throws.
 * @see ../🧪️tests/📌️pins/🟦️.ts */
export function remoteWorkspacePinsOfV1(root:string,files:readonly string[],args:Readonly<Record<string,unknown>>,read:(path:string)=>Uint8Array=path=>readFileSync(path)):readonly RemotePinV1[]{
 const named=[args.workspace].flat().filter((value):value is string=>typeof value==="string");
 const directory=named[0]?.replace(/\/+$/u,"");
 if(named.length!==1||directory===undefined||!checkoutTestPathIsV1(directory))return[];
 try{return files.map(file=>({path:`${directory}/${file}`,sha256:createHash("sha256").update(read(join(root,directory,file))).digest("hex")}));}catch{return[];}
}
