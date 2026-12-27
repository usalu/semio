/** 💽️ Persisted owner facts and sealed plans: a half of an owner (inputs, commands or targets) is stored once per content digest of the rows it was observed through, a restart or another worker adopts it only after every check passed (format, registry, question, digest of the rows, hash of the body and the live verdict `holds` of the rows), and a plan is sealed once per source digest over the hashes of those records. Nothing here trusts a stored byte: a failed check is a miss and the half is derived anew.
 * @see ./🧬️schema/🔣️.json
 * @see ../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🪪️owner-vouch/🟦️.ts */
import {createHash,randomUUID} from "node:crypto";
import {closeSync,constants,existsSync,fstatSync,linkSync,lstatSync,mkdirSync,openSync,readFileSync,readSync,readdirSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {encodeCheckpointRecordV1,decodeCheckpointRecordV1} from "../🗜️codec/🟨️.mjs";
import {dirname,join} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const sha256=text=>createHash("sha256").update(text).digest("hex");
const order=(left,right)=>{let at=0;for(;at<left.length&&at<right.length;at++){const x=left.charCodeAt(at),y=right.charCodeAt(at);if(x!==y)return x-y;}return left.length-right.length;};
/** 🔢️ The canonical JSON text of a value: object keys in UTF-16 order, no whitespace; the one text every digest of this module is taken over, byte for byte equal in the Python oracle. */
export function canonicalJsonV1(value){
 if(value===null||typeof value!=="object")return JSON.stringify(value);
 if(Array.isArray(value))return "["+value.map(canonicalJsonV1).join(",")+"]";
 return "{"+Object.keys(value).sort(order).map(key=>JSON.stringify(key)+":"+canonicalJsonV1(value[key])).join(",")+"}";
}
/** 🧮️ The digest of the rows a half was observed through: kind, path and fact of every row in the order of kind then path. */
export function rowDigestV1(rows){
 return sha256(canonicalJsonV1([...rows].sort((a,b)=>order(a.kind+"\0"+a.path,b.kind+"\0"+b.path)).map(row=>[row.kind,row.path,row.fact])));
}
/** 🗝️ The file name of one half of an owner: a digest of the owner and its question. */
export function halfKeyV1(owner,question){return sha256(owner+"\0"+question);}
/** 🗣️ The bilingual line of a verdict, English then German, its text declared by the schema. */
export function describeVerdictV1(code,values={}){
 const text=schema.definitions.Verdict.const[code],fill=language=>Object.entries(values).reduce((line,[key,value])=>line.replaceAll("{"+key+"}",String(value)),text[language]);
 return fill("en")+" | "+fill("de");
}
const policy=schema.definitions.CodecPolicy.const;
const recordPath=(root,owner,question)=>join(root,policy.namespace,halfKeyV1(owner,question)+".pack");
const writeAtomic=(file,bytes)=>{mkdirSync(dirname(file),{recursive:true});const temporary=file+"."+randomUUID()+".tmp";try{writeFileSync(temporary,bytes);renameSync(temporary,file);}finally{rmSync(temporary,{force:true});}};
const encodeBody=body=>{
 const length=Buffer.byteLength(body,"utf8");if(length<1||length>policy.maximumPlainBytes)throw Error("Bounded persisted graph body required");const plain=Buffer.from(body,"utf8");
 const encoded=encodeCheckpointRecordV1(plain);if(encoded.bytes.length>policy.maximumCompressedBytes)throw Error("Bounded persisted graph compressed body required");
 const header=Buffer.from(JSON.stringify({version:2,codec:"gzip",...encoded.index})+"\n");if(header.length>policy.maximumHeaderBytes)throw Error("Bounded persisted graph header required");
 return Buffer.concat([header,encoded.bytes]);
};
const readBody=file=>{
 let fd;try{
  const pathBefore=constants.O_NOFOLLOW?undefined:lstatSync(file);if(pathBefore&&(!pathBefore.isFile()||pathBefore.isSymbolicLink()))return undefined;
  fd=openSync(file,constants.O_RDONLY|(constants.O_NOFOLLOW??0)|(constants.O_NONBLOCK??0));const before=fstatSync(fd),size=before.size;
  if(!before.isFile()||pathBefore&&(pathBefore.dev!==before.dev||pathBefore.ino!==before.ino)||!Number.isSafeInteger(size)||size<1||size>policy.maximumHeaderBytes+policy.maximumCompressedBytes)return undefined;
  const packed=Buffer.alloc(size);for(let at=0;at<size;){const count=readSync(fd,packed,at,size-at,at);if(!count)return undefined;at+=count;}
  const after=fstatSync(fd);if(after.dev!==before.dev||after.ino!==before.ino||after.size!==before.size||after.mtimeMs!==before.mtimeMs)return undefined;
  const end=packed.indexOf(10);if(end<1||end>=policy.maximumHeaderBytes)return undefined;const head=JSON.parse(packed.subarray(0,end).toString("utf8"));
  if(!head||Object.keys(head).sort().join(",")!=="bytes,codec,hash,plainBytes,plainHash,version"||head.version!==2||head.codec!=="gzip"||!Number.isSafeInteger(head.bytes)||head.bytes<1||head.bytes>policy.maximumCompressedBytes||!Number.isSafeInteger(head.plainBytes)||head.plainBytes<1||head.plainBytes>policy.maximumPlainBytes||typeof head.hash!=="string"||typeof head.plainHash!=="string"||!/^[a-f0-9]{64}$/u.test(head.hash)||!/^[a-f0-9]{64}$/u.test(head.plainHash))return undefined;
  const plain=decodeCheckpointRecordV1(packed.subarray(end+1),head,policy.maximumPlainBytes);if(!plain)return undefined;
  return {body:new TextDecoder("utf-8",{fatal:true}).decode(plain),sha256:head.plainHash};
 }catch{return undefined;}finally{if(fd!==undefined)closeSync(fd);}
};
/** 💾️ Stores one half of an owner under its content digest and returns the hash of the stored body, the hash a plan seal names. */
export function storeHalfV1({root,format,registryDigest,owner,half,question,facts,rows}){
 const record={format,registryDigest,owner,half,question,facts,rows,rowDigest:rowDigestV1(rows)},body=canonicalJsonV1(record);
 if(Buffer.byteLength(body,"utf8")>policy.maximumPlainBytes)throw Error("Bounded persisted graph body required");const recordSha=sha256(body);
 writeAtomic(recordPath(root,owner,question),encodeBody(body));
 return recordSha;
}
/** 🔍️ Adopts a stored half (one file per owner and question, the newest registry and format replace the older) only if every check passes; `holds` is the live verdict of the rows (the observation judge of the caller) and `signal` ends the check between the steps. A miss names its reason (a key of the verdict text). */
export async function adoptHalfV1({root,format,registryDigest,owner,half,question,holds,signal}){
 signal?.throwIfAborted();
 const file=recordPath(root,owner,question),miss=reason=>({kind:"miss",reason,text:describeVerdictV1(reason,{owner,half})});
 if(!existsSync(file))return miss("absent");
 let record,body;
 try{const stored=readBody(file);if(!stored)return miss("corrupt");body=stored;record=JSON.parse(stored.body);}catch{return miss("corrupt");}
 if(record.format!==format)return miss("format");
 if(record.registryDigest!==registryDigest)return miss("registry");
 if(record.owner!==owner||record.question!==question||record.half!==half)return miss("identity");
 if(!Array.isArray(record.rows)||rowDigestV1(record.rows)!==record.rowDigest)return miss("digest");
 signal?.throwIfAborted();
 if(!await holds(record.rows))return miss("stale");
 signal?.throwIfAborted();
 return {kind:"hit",facts:record.facts,rows:record.rows,recordSha:body.sha256,text:describeVerdictV1("hit",{owner,half})};
}
/** 🔏️ The seal of a plan: the owners with the hashes of their stored records and the digest over all of it. */
export function sealPlanV1({format,sourceDigest,registryDigest,membershipDigest,owners}){
 const sorted=[...owners].sort(rowOrder).map(({owner,question,recordSha})=>({owner,question,recordSha}));
 return {format,sourceDigest,registryDigest,membershipDigest,owners:sorted,planDigest:planDigestV1({format,sourceDigest,registryDigest,membershipDigest,owners:sorted})};
}
const rowOrder=(a,b)=>order(a.owner,b.owner)||order(a.question,b.question);
/** 🧮️ The digest a seal must carry. */
export function planDigestV1({format,sourceDigest,registryDigest,membershipDigest,owners}){
 return sha256(canonicalJsonV1([format,sourceDigest,registryDigest,membershipDigest,[...owners].sort(rowOrder).map(row=>[row.owner,row.question,row.recordSha])]));
}
const sealPath=(root,format,sourceDigest)=>join(root,policy.namespace,"plan",sha256(format),sha256(sourceDigest)+".json");
/** 📤️ Publishes a seal under its source digest with an exclusive create: the first seal of a source wins and a later one is never written over it; returns whether this call published it. */
export function publishSealV1(root,seal){
 const file=sealPath(root,seal.format,seal.sourceDigest);
 if(existsSync(file))return false;
 mkdirSync(dirname(file),{recursive:true});
 const temporary=file+"."+randomUUID()+".tmp";
 try{writeFileSync(temporary,JSON.stringify(seal));try{linkSync(temporary,file);return true;}catch(error){if(error.code==="EEXIST")return false;throw error;}}finally{rmSync(temporary,{force:true});}
}
/** 📥️ Reads the seal of a source and checks it: its digest over its owners, and that it names the format, source and registry the worker asks for. */
export function adoptSealV1({root,format,sourceDigest,registryDigest}){
 const file=sealPath(root,format,sourceDigest);
 if(!existsSync(file))return {kind:"miss",reason:"seal-absent",text:describeVerdictV1("seal-absent",{source:sourceDigest})};
 let seal;try{seal=JSON.parse(readFileSync(file,"utf8"));}catch{seal=undefined;}
 return verifySealV1(seal,{format,sourceDigest,registryDigest});
}
/** 🔏️ Checks a seal value read from anywhere (a file, the store, the fleet): its shape, its digest over its rows, and that it names the asked format, registry and, when one is asked, source. */
export function verifySealV1(seal,{format,sourceDigest,registryDigest}){
 const source=sourceDigest??seal?.sourceDigest??"?",miss=reason=>({kind:"miss",reason,text:describeVerdictV1(reason,{source})});
 if(seal===null||typeof seal!=="object"||!Array.isArray(seal.owners)||seal.owners.some(row=>typeof row?.owner!=="string"||typeof row.question!=="string"||!/^[0-9a-f]{64}$/.test(row.recordSha??"")))return miss("seal-tampered");
 if(planDigestV1(seal)!==seal.planDigest)return miss("seal-tampered");
 if(seal.format!==format||(sourceDigest!==undefined&&seal.sourceDigest!==sourceDigest)||seal.registryDigest!==registryDigest)return miss("seal-other");
 return {kind:"hit",seal,text:describeVerdictV1("seal-adopted",{source,owners:seal.owners.length})};
}
/** 📖️ The stored body text of one half, or undefined when none is stored: what a builder publishes to the content store. */
export function readHalfBodyV1(root,owner,question){
 return readBody(recordPath(root,owner,question))?.body;
}
/** 📥️ Installs the body of a half fetched from the fleet: only a body whose hash equals the hash the seal names and that is a record of the asked owner and question is written; the live checks of `adoptHalfV1` still apply when it is adopted. */
export function installHalfBodyV1(root,{owner,question,recordSha},body){
 if(Buffer.byteLength(body,"utf8")>policy.maximumPlainBytes||sha256(body)!==recordSha)return false;
 let record;try{record=JSON.parse(body);}catch{return false;}
 if(record?.owner!==owner||record.question!==question)return false;
 writeAtomic(recordPath(root,owner,question),encodeBody(body));
 return true;
}
/** 🏗️ The worker that plans for the fleet: the largest memory among the workers that are ready or execute-only (the total memory when the row names it, else the available), the first by name on a tie, the fallback when none qualifies. */
export function chooseBuilderV1(workers,fallback="g1-server"){
 const usable=workers.filter(row=>row.liveness==="ready"||row.liveness==="execute-only"),size=row=>row.totalMegabytes??row.availableMegabytes??0;
 return usable.sort((a,b)=>size(b)-size(a)||order(a.origin,b.origin))[0]?.origin??fallback;
}
/** 🎯️ The owners the closure of some roots reaches in a reachability index (owner to the owners it reaches), roots included, in UTF-16 order; an unknown root or reached owner is refused like an unknown canonical owner. */
export function closureOwnersV1(reach,roots){
 const seen=new Set(),stack=[...roots];
 while(stack.length){
  const name=stack.pop();
  if(seen.has(name))continue;
  if(!Object.hasOwn(reach,name))throw Error("Unknown canonical build owner: "+name);
  seen.add(name);
  for(const next of reach[name])stack.push(next);
 }
 return [...seen].sort(order);
}
/** 🗂️ The halves stored under a root for one format and registry, each with its body and the hash of the body: what a builder seals. A damaged file is skipped. */
export function listHalvesV1(root,format,registryDigest){
 const directory=join(root,policy.namespace),rows=[];
 let names;try{names=readdirSync(directory).filter(name=>/^[a-f0-9]{64}\.pack$/u.test(name));}catch{return rows;}
 for(const name of names)try{
  const stored=readBody(join(directory,name));
  if(!stored)continue;
  const record=JSON.parse(stored.body);
  if(record.format===format&&record.registryDigest===registryDigest)rows.push({owner:record.owner,question:record.question,recordSha:stored.sha256,body:stored.body});
 }catch{}
 return rows;
}
