import {createHash} from "node:crypto";
import {readdirSync,readFileSync,renameSync,statSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {drainV1} from "../../⏯️steps/🟦️.ts";

/** 📇️ What the listing touches; tests count the directory reads. */
export type ListingPortsV1=Readonly<{readdir?:(directory:string,options:{withFileTypes:true})=>import("node:fs").Dirent[];stamp?:(directory:string)=>number}>;
/** 📇️ Which files belong in the list and which directories are never entered; `signature` names the rule so an index made under another rule is never reused. */
export type ListingRulesV1=Readonly<{skipDirectories:readonly string[];accepts:(path:string)=>boolean;signature?:string}>;
/** 📇️ Bounds and reports one listing: cancelled by `signal`, `progress` receives the number of directories visited so far. */
export type ListingControlV1=Readonly<{signal?:AbortSignal;progress?:(directories:number)=>void}>;
type NodeV1=Readonly<{stamp:number;files:readonly string[];dirs:readonly string[]}>;
type IndexV1=Readonly<{version:1;signature:string;nodes:Readonly<Record<string,NodeV1>>}>;

const signatureOf=(rules:ListingRulesV1):string=>createHash("sha256").update(JSON.stringify([rules.skipDirectories,rules.signature??rules.accepts.toString()])).digest("hex");
const load=(path:string|undefined,signature:string):Record<string,NodeV1>=>{
 if(path===undefined)return{};
 try{const index=JSON.parse(readFileSync(path,"utf8")) as IndexV1;return index.version===1&&index.signature===signature&&typeof index.nodes==="object"&&index.nodes!==null?{...index.nodes}:{};}catch{return{};}
};

/** 📇️ Lists the accepted files below `roots` and walks only what changed: a directory whose modification stamp equals the stored one is not read again (its stored names are used), so an unchanged tree costs one `stat` per directory instead of one read; a directory that changed, appeared or is not known is read, a directory that vanished is dropped. The index (`indexPath`, written atomically) is replaced when the rule differs, is corrupt or foreign. Cancellable and reporting progress.
 * @see ./🧪️tests/🟦️.test.ts the equality with a plain walk and the count of directory reads */
export function listIndexedFilesV1(roots:readonly string[],rules:ListingRulesV1,indexPath?:string,ports:ListingPortsV1={},control:ListingControlV1={}):string[]{
 return drainV1(listIndexedFileStepsV1(roots,rules,indexPath,ports,control));
}

/** 🚶️ {@link listIndexedFilesV1} as steps, one per directory, so a driver may let the event loop run between them. */
export function* listIndexedFileStepsV1(roots:readonly string[],rules:ListingRulesV1,indexPath?:string,ports:ListingPortsV1={},control:ListingControlV1={}):Generator<void,string[]>{
 const signature=signatureOf(rules),known=load(indexPath,signature),next:Record<string,NodeV1>={},found:string[]=[],read=ports.readdir??readdirSync,stampOf=ports.stamp??(directory=>statSync(directory).mtimeMs);
 let visited=0,changed=false;
 function* walk(directory:string):Generator<void,void>{
  yield;
  control.signal?.throwIfAborted();
  let stamp:number;
  try{stamp=stampOf(directory);}catch{changed=true;return;}
  let node=known[directory];
  if(node===undefined||node.stamp!==stamp){
   const files:string[]=[],dirs:string[]=[];
   try{for(const entry of read(directory,{withFileTypes:true})){if(rules.skipDirectories.includes(entry.name))continue;if(entry.isDirectory())dirs.push(entry.name);else if(entry.isFile()&&rules.accepts(join(directory,entry.name)))files.push(entry.name);}}catch{changed=true;return;}
   node={stamp,files,dirs};changed=true;
  }
  next[directory]=node;visited++;control.progress?.(visited);
  for(const name of node.files)found.push(join(directory,name));
  for(const name of node.dirs)yield* walk(join(directory,name));
 }
 for(const root of roots)yield* walk(root);
 if(indexPath!==undefined&&(changed||Object.keys(known).length!==Object.keys(next).length)){
  const temporary=indexPath+"."+process.pid+".tmp";
  try{writeFileSync(temporary,JSON.stringify({version:1,signature,nodes:next} satisfies IndexV1));renameSync(temporary,indexPath);}catch{}
 }
 return found;
}
