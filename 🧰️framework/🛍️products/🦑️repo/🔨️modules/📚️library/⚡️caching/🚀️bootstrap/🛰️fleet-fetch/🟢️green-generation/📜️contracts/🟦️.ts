import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import compatibility from "../../../../../🏗️build/⌨️command/🛂️admission/🧬️schema/🤝️compatibility.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

/** 📜️ The contract files of the checkout that a repo binary embeds and refuses when they changed behaviourally.
 * @see ../🧬️schema/🔣️.json `Contracts` */
export const GREEN_CONTRACTS_V1=schema.definitions.Contracts.const as readonly Readonly<{path:string;kind:"facts"|"ledger"|"capacity-policy"}>[];
const sha=(text:string|Uint8Array):string=>createHash("sha256").update(text).digest("hex"),pointer=(segment:string)=>segment.replace(/~/gu,"~0").replace(/\//gu,"~1");
const ignored=new Set<string>(compatibility.ignoredKeywords),definitions=new Set<string>(compatibility.ignoredDefinitions),opaques=new Set<string>(compatibility.opaqueKeywords);

function walk(value:unknown,path:string,opaque:boolean,names:boolean,out:Set<string>):void{
 if(Array.isArray(value)){
  out.add(`${path}#array`);
  value.forEach((row,index)=>{if(typeof row==="object"&&row!==null)walk(row,`${path}/${index}`,opaque,false,out);else out.add(`${path}[${JSON.stringify(row)}]`);});
 }else if(typeof value==="object"&&value!==null){
  out.add(`${path}#object`);
  for(const [key,child] of Object.entries(value)){
   if(!opaque&&!names&&ignored.has(key))continue;
   if(names&&path.endsWith("/definitions")&&definitions.has(key))continue;
   walk(child,`${path}/${pointer(key)}`,opaque||(!names&&opaques.has(key)),!opaque&&!names&&(key==="properties"||key==="definitions"),out);
  }
 }else out.add(`${path}=${JSON.stringify(value)}`);
}

/** 🧬️ The behavioural facts of a contract schema: everything except descriptions, titles, examples and the message definitions, as the sorted fact list whose equality means the same behaviour. A pure function.
 * @see ../../../../../🏗️build/⌨️command/🛂️admission/🤝️compatibility/🦀️.rs */
export function greenContractFactsV1(text:string):readonly string[]{const out=new Set<string>();walk(JSON.parse(text),"",false,false,out);return [...out].sort();}

const canonical=(value:unknown):string=>Array.isArray(value)?`[${value.map(canonical).join(",")}]`:typeof value==="object"&&value!==null?`{${Object.keys(value).sort().map(key=>`${JSON.stringify(key)}:${canonical((value as Record<string,unknown>)[key])}`).join(",")}}`:JSON.stringify(value);

/** 🪞️ The shape of a policy value as the binary reads it: the keys of every object and the kind of every leaf or array, never a value (the binary serves the checkout's own policy whenever it has every key of the compiled one with the same kind, so a retuned value cannot make a generation incompatible). A pure function.
 * @see ../../../../../../🏗️build/🌡️host-capacity/⌨️command/📜️contract/🦀️.rs `conforms` */
export function greenPolicyShapeV1(value:unknown):unknown{
 if(Array.isArray(value))return "array";
 if(typeof value==="object"&&value!==null)return Object.fromEntries(Object.entries(value).map(([key,child])=>[key,greenPolicyShapeV1(child)]));
 return value===null?"null":typeof value;
}

/** 🔏️ The digest of one contract text of its kind: `facts` the digest of the behavioural facts, `ledger` the digest of the behavioural facts of each subtree the `x-contract` pointers name (prose of a named definition is free, as it is for the binary), `capacity-policy` the digest of the shape of the `hostCapacity` subtree ({@link greenPolicyShapeV1}). `undefined` when the text is not of the shape of its kind. A pure function.
 * @see ../🧪️tests/🔣️.json */
export function greenContractDigestV1(kind:"facts"|"ledger"|"capacity-policy",text:string):string|undefined{
 try{
  if(kind==="facts")return sha(greenContractFactsV1(text).join("\n"));
  const document=JSON.parse(text) as Record<string,unknown>;
  if(kind==="capacity-policy")return document.hostCapacity===undefined?undefined:sha(canonical(greenPolicyShapeV1(document.hostCapacity)));
  const pointers=document["x-contract"];
  if(!Array.isArray(pointers))return undefined;
  return sha(canonical(pointers.map(at=>{let node:unknown=document;for(const part of String(at).split("/").slice(1))node=(node as Record<string,unknown>|undefined)?.[part.replace(/~1/gu,"/").replace(/~0/gu,"~")];return [at,greenContractFactsV1(JSON.stringify(node))];})));
 }catch{return undefined;}
}

/** 📑️ Reads each declared file and derives its semantic digest from the same bytes. */
export function greenContractDocumentsV1(root:string):readonly Readonly<{path:string;bytes:Buffer;digest:string}>[]|undefined{
 const out:{path:string;bytes:Buffer;digest:string}[]=[];
 for(const row of GREEN_CONTRACTS_V1)try{
  const bytes=readFileSync(join(root,...row.path.split("/"))),digest=greenContractDigestV1(row.kind,bytes.toString("utf8"));
  if(digest===undefined)return undefined;
  out.push({path:row.path,bytes,digest});
 }catch{return undefined;}
 return out;
}

/** 📖️ The contract digests of the checkout at `root` (one per declared file), or those a binary embeds verbatim. */
export function greenContractsV1(root:string,binary?:Uint8Array):Readonly<Record<string,string>>|undefined{
 const documents=greenContractDocumentsV1(root),bytes=binary===undefined?undefined:Buffer.from(binary.buffer,binary.byteOffset,binary.byteLength);
 if(documents===undefined||(bytes!==undefined&&documents.some(document=>bytes.indexOf(document.bytes)<0)))return undefined;
 return Object.fromEntries(documents.map(document=>[document.path,document.digest]));
}
