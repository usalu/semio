import {setImmediate} from "node:timers/promises";
import {compileJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import selectionSchema from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧬️schema/extent.json" with {type:"json"};
import {snapshotFingerprintExecutableV1} from "../../📋️inventory/🪪️fingerprint/🟦️.ts";
import type {PackedTableV1} from "../../🗜️packed-table/🟦️.ts";
import schema from "./🔣️.json" with {type:"json"};

const limits=schema.definitions.Limits.const;
const validateSelection=compileJsonSchemaSubset(selectionSchema);
const coordinatePattern=new RegExp(schema.definitions.Coordinate.pattern,"u");
const hashPattern=new RegExp(schema.definitions.Digest.pattern,"u");
const regularFingerprint=/^[0-9]+:-?[0-9]+:[0-9]+:[x-]:$/u;
const identity=(path:string)=>path.normalize("NFC").toLowerCase();
const coordinate=(path:string)=>path.length<=schema.definitions.Coordinate.maxLength&&coordinatePattern.test(path)&&path.split("/").every(part=>part!==""&&part!=="."&&!part.endsWith(".")&&!part.endsWith(" "));
const beneath=(path:string,root:string)=>path.startsWith(root+"/");
const order=(left:Member,right:Member)=>Buffer.compare(Buffer.from(left.path),Buffer.from(right.path));
type Query=Readonly<{path:string;kind:"file"|"directory";required:boolean}>;
type Member=Readonly<{path:string;sha256:string;executable:boolean}>;
type Evidence=Readonly<{path:string;kind:Query["kind"];present:boolean;files:readonly Member[]}>;

/** 🗺️ Projects closed portable membership without materializing the packed cut's unrelated file rows. */
export async function snapshotPackedExtentV1(table:PackedTableV1,selection:unknown,signal:AbortSignal):Promise<readonly Evidence[]|undefined>{
 signal.throwIfAborted();
 if(table.size>limits.maximumRows||validateSelection.validate(selection).length)return;
 const queries=(selection as {entries:readonly Query[]}).entries.map(query=>({...query,key:identity(query.path),files:[] as Member[]}));
 if(queries.some(({path,key},at)=>!coordinate(path)||queries.some((other,i)=>i!==at&&(key===other.key||beneath(key,other.key)))))return;
 const nodes=new Map<string,{path:string;file:boolean}>();
 let files=0;
 for(let row=0;row<table.size;row++){
  if(row%limits.yieldRows===0){
   if(row!==0)await setImmediate();
   signal.throwIfAborted();
  }
  const path=table.keyAt(row),key=identity(path);
  const query=queries.find(asked=>key===asked.key||beneath(key,asked.key));
  if(!query){
   if(queries.some(asked=>beneath(asked.key,key)))return;
   continue;
  }
  const exact=key===query.key;
  if(query.kind==="file"?path!==query.path:exact||!beneath(path,query.path))return;
  if(!coordinate(path)||++files>limits.maximumFiles)return;
  const fingerprint=table.valueAt(row),sha256=table.valueAt(row,1);
  if(!fingerprint||!regularFingerprint.test(fingerprint)||!sha256||!hashPattern.test(sha256))return;
  for(let name=path;;){
   const file=name===path,nodeKey=identity(name),prior=nodes.get(nodeKey);
   if(prior){
    if(file||prior.file||prior.path!==name)return;
    break;
   }
   if(nodes.size>=limits.maximumNodes)return;
   nodes.set(nodeKey,{path:name,file});
   const slash=name.lastIndexOf("/");
   if(slash<0)break;
   name=name.slice(0,slash);
  }
  query.files.push(Object.freeze({path,sha256,executable:snapshotFingerprintExecutableV1(fingerprint)}));
 }
 signal.throwIfAborted();
 if(queries.some(query=>query.required&&query.files.length===0))return;
 return Object.freeze(queries.map(({path,kind,files})=>Object.freeze({path,kind,present:files.length!==0,files:Object.freeze(files.sort(order))})));
}
