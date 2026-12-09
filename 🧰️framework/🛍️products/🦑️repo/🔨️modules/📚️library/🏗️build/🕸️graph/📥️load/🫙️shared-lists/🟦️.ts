import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";
import{createHash}from"node:crypto";

/** 🫙️ What one encoding of owner facts saved: the chunks stored once in the table, the chunk references that stand for them and the array slots those references expand to again. */
export type SharedListsV1={readonly text:string;readonly chunks:number;readonly references:number;readonly slots:number};

const CHUNKS_V1="\u0000chunks",FACTS_V1="\u0000facts",REF_V1="\u0000ref",RAW_V1="\u0000raw";
const MINIMUM_LENGTH_V1=64,CUT_MASK_V1=31,MINIMUM_CHUNK_V1=8,MAXIMUM_CHUNK_V1=128;

const reserved=(value:unknown):boolean=>{
  if(Array.isArray(value)){for(const item of value)if(reserved(item))return true;return false;}
  if(value!==null&&typeof value==="object"){for(const key of Object.keys(value))if(key.charCodeAt(0)===0||reserved((value as Record<string,unknown>)[key]))return true;}
  return false;
};
const flat=(list:readonly unknown[]):boolean=>{for(const item of list)if(item!==null&&typeof item==="object")return false;return true;};
const copy=(value:unknown):unknown=>{
  if(Array.isArray(value))return value.map(copy);
  if(value!==null&&typeof value==="object"){const out:Record<string,unknown>={};for(const [name,item] of Object.entries(value))out[name]=copy(item);return out;}
  return value;
};
const fnv=(text:string):number=>{let hash=0x811c9dc5;for(let at=0;at<text.length;at++){hash^=text.charCodeAt(at);hash=Math.imul(hash,0x01000193);}return hash>>>0;};
const digest=(texts:readonly string[]):string=>createHash("sha1").update(texts.join("\u0001")).digest("base64");

type SplitV1={readonly keys:readonly string[];readonly ends:readonly number[]};
const split=(list:readonly unknown[]):SplitV1=>{
  const keys:string[]=[],ends:number[]=[];let texts:string[]=[];
  for(let at=0;at<list.length;at++){
    const text=JSON.stringify(list[at])??"null";texts.push(text);
    if((texts.length>=MINIMUM_CHUNK_V1&&(fnv(text)&CUT_MASK_V1)===0)||texts.length>=MAXIMUM_CHUNK_V1||at===list.length-1){keys.push(digest(texts));ends.push(at+1);texts=[];}
  }
  return{keys,ends};
};

/** 🫙️ The JSON text of owner facts in which every array of at least 64 elements is cut into content-defined chunks (a cut falls after an element whose hash says so, so an element added or removed moves only the chunk it sits in), each distinct chunk is written once in a table and the array becomes `{"\u0000ref":[chunk numbers]}`. Targets of one project repeat nearly the same input list (the files of the `repo` script closure, 3.7 k paths, differing by a few paths) in each of their 90 targets; the persisted facts of such a project shrink from tens of megabytes to about one list. Facts that hold no repeated chunk are plain `JSON.stringify` text, so both shapes read through one decoder; facts that use a key reserved for the envelope (a leading NUL) are wrapped raw and never rewritten.
 * @see ../📚️owner-facts-pages/🟦️.ts
 * @see ../🧠️admission-memo/🟦️.ts */
export function encodeSharedListsV1(facts:unknown):SharedListsV1{
  const plain=()=>({text:JSON.stringify(facts),chunks:0,references:0,slots:0});
  if(facts===undefined)return plain();
  if(reserved(facts))return{text:JSON.stringify({[RAW_V1]:true,[FACTS_V1]:facts}),chunks:0,references:0,slots:0};
  const splits=new Map<readonly unknown[],SplitV1>(),uses=new Map<string,number>();
  const scan=(value:unknown):void=>{
    if(Array.isArray(value)){
      if(value.length>=MINIMUM_LENGTH_V1){const parts=split(value);splits.set(value,parts);for(const key of parts.keys)uses.set(key,(uses.get(key)??0)+1);return;}
      for(const item of value)scan(item);return;
    }
    if(value!==null&&typeof value==="object")for(const item of Object.values(value))scan(item);
  };
  scan(facts);
  let repeated=false;
  for(const count of uses.values())if(count>1){repeated=true;break;}
  if(!repeated)return plain();
  const numbers=new Map<string,number>(),table:unknown[][]=[];let references=0,slots=0;
  const rewrite=(value:unknown):unknown=>{
    if(Array.isArray(value)){
      const parts=splits.get(value);
      if(parts!==undefined){
        const ids:number[]=[];let from=0;
        for(let at=0;at<parts.keys.length;at++){
          const key=parts.keys[at]!,end=parts.ends[at]!;let id=numbers.get(key);
          if(id===undefined){id=table.length;numbers.set(key,id);table.push(value.slice(from,end));}
          ids.push(id);from=end;
        }
        references+=ids.length;slots+=value.length;
        return{[REF_V1]:ids};
      }
      return value.map(rewrite);
    }
    if(value!==null&&typeof value==="object"){const out:Record<string,unknown>={};for(const [name,item] of Object.entries(value))out[name]=rewrite(item);return out;}
    return value;
  };
  const rewritten=rewrite(facts);
  return{text:JSON.stringify({[CHUNKS_V1]:table,[FACTS_V1]:rewritten}),chunks:table.length,references,slots};
}

/** 🫙️ The facts of parsed JSON written by `encodeSharedListsV1`: a plain value is returned as it is, an enveloped one is expanded in place, each reference becoming its own array made of its chunks (the strings of a flat chunk stay the one instance the parse made; a chunk with objects is copied), so no two places of the facts share an array or object a consumer might change. */
export function decodeSharedListsV1(value:unknown):unknown{
  if(value===null||typeof value!=="object"||Array.isArray(value))return value;
  const envelope=value as Record<string,unknown>;
  if(envelope[RAW_V1]===true&&Object.hasOwn(envelope,FACTS_V1))return envelope[FACTS_V1];
  if(!Object.hasOwn(envelope,CHUNKS_V1)||!Object.hasOwn(envelope,FACTS_V1)||!Array.isArray(envelope[CHUNKS_V1]))return value;
  const table=envelope[CHUNKS_V1] as readonly (readonly unknown[])[],plain=table.map(chunk=>Array.isArray(chunk)&&flat(chunk));
  const join=(ids:unknown):unknown[]=>{
    if(!Array.isArray(ids))throw refuseBuildV1("failed","graph.shared-list-reference-malformed");
    const out:unknown[]=[];
    for(const id of ids){
      const chunk=table[id as number];
      if(!Array.isArray(chunk))throw refuseBuildV1("failed","graph.shared-list-reference-out-of-range");
      if(plain[id as number])for(let at=0;at<chunk.length;at++)out.push(chunk[at]);
      else for(let at=0;at<chunk.length;at++)out.push(copy(chunk[at]));
    }
    return out;
  };
  const expand=(node:unknown):unknown=>{
    if(Array.isArray(node)){for(let at=0;at<node.length;at++)node[at]=expand(node[at]);return node;}
    if(node!==null&&typeof node==="object"){
      const record=node as Record<string,unknown>,keys=Object.keys(record);
      if(keys.length===1&&keys[0]===REF_V1)return join(record[REF_V1]);
      for(const key of keys)record[key]=expand(record[key]);
    }
    return node;
  };
  return expand(envelope[FACTS_V1]);
}

/** 🫙️ Reads the text of persisted owner facts back to the facts. */
export function parseSharedListsV1(text:string):unknown{
  return decodeSharedListsV1(JSON.parse(text));
}
