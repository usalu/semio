/** 🪞️ The head divergence self-check of the fleet: the bounded summary of the heads of a manifest that every replica publishes next to its attestation (`origins/<origin>/heads.json`, record `Heads` of the attest schema), and the pure judgements on it: the relation of two cuts, the comparison of two records at their cuts, the findings of a set of records and the verdict of the coordinator on a repair. Plain `.mjs` so the healer sidecar and the supervisor run it without a type step; twins are `./🦀️.rs` and the oracle `./🧪️tests/🐍️.py`, all over the one fixture.
 * @see ./🧬️schema/🔣️.json
 * @see ./🧪️tests/🧫️fixtures/🔣️.json
 */
import {existsSync,readFileSync,readdirSync,statSync} from "node:fs";
import {join} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 📐️ The policy of the self-check. */
export const HEADS_POLICY_V1=Object.freeze(schema.definitions.Policy.const);

/** 🗣️ The typed notices of the repair, both languages. */
export const HEADS_MESSAGES_V1=Object.freeze(schema.definitions.Messages.const);

const policy=HEADS_POLICY_V1,encoder=new TextEncoder();

const fnv32=bytes=>{let hash=0x811c9dc5;for(const byte of bytes){hash^=byte;hash=Math.imul(hash,0x01000193);}return hash>>>0;};
const fmix32=value=>{let hash=value;hash^=hash>>>16;hash=Math.imul(hash,0x85ebca6b);hash^=hash>>>13;hash=Math.imul(hash,0xc2b2ae35);hash^=hash>>>16;return hash>>>0;};
const hex32=value=>value.toString(16).padStart(8,"0");

/** 🪣️ The bucket of a path: the low eight bits of the 32-bit FNV-1a hash over its UTF-8 bytes. */
export const headsBucketV1=path=>fnv32(encoder.encode(path))&(policy.bucketCount-1);

/** 🔢️ The 32-bit FNV-1a hash of a text, as eight hex characters. */
export const headsFnv32V1=text=>hex32(fnv32(encoder.encode(text)));

/** 🧮️ The term of one head: the avalanche of the FNV-1a hash of `path NUL hlc`. */
export const headsTermV1=(path,hlc)=>fmix32(fnv32(encoder.encode(`${path}\0${hlc}`)));

/** 🌳️ The root over the text of the buckets: the 64-bit FNV-1a hash as sixteen hex characters. */
export function headsRootV1(buckets){
 let hash=0xcbf29ce484222325n;
 for(const byte of encoder.encode(buckets)){hash^=BigInt(byte);hash=(hash*0x100000001b3n)&0xffffffffffffffffn;}
 return hash.toString(16).padStart(16,"0");
}

/** 🧾️ The summary of the heads `rows` (`{path,hlc}` of every live shared path): the number of rows, the 256 buckets (xor of the terms of the bucket, 8 hex characters each), their root, the sample of the newest `limit` heads (newest hlc first, then path; paths longer than `maximumPathBytes` are never listed) and its floor (the oldest hlc of a full sample, else the empty text: a head that is not listed is at most the floor). */
export function headsSummaryV1(rows,limit=policy.sampleLimit){
 const cells=new Array(policy.bucketCount).fill(0),listed=[];
 for(const row of rows){
  cells[headsBucketV1(row.path)]^=headsTermV1(row.path,row.hlc);
  if(encoder.encode(row.path).length<=policy.maximumPathBytes)listed.push({path:row.path,hlc:row.hlc});
 }
 const buckets=cells.map(cell=>hex32(cell>>>0)).join("");
 listed.sort((left,right)=>left.hlc>right.hlc?-1:left.hlc<right.hlc?1:left.path<right.path?-1:left.path>right.path?1:0);
 const sample=listed.slice(0,limit);
 return {rows:rows.length,root:headsRootV1(buckets),buckets,floor:listed.length>limit?sample.at(-1).hlc:"",sample};
}

/** ✂️ How the cut `left` stands to the cut `right` (`{origin:{segment,bytes}}`, a missing origin counts from zero): `equal`, `ahead` (nowhere behind), `behind` (nowhere ahead) or `apart`. */
export function headsRelationV1(left,right){
 let ahead=false,behind=false;
 for(const origin of new Set([...Object.keys(left??{}),...Object.keys(right??{})])){
  const one=left?.[origin]??{segment:0,bytes:0},two=right?.[origin]??{segment:0,bytes:0};
  if(one.segment!==two.segment?one.segment>two.segment:one.bytes>two.bytes)ahead=true;
  else if(one.segment!==two.segment||one.bytes!==two.bytes)behind=true;
 }
 return ahead&&behind?"apart":ahead?"ahead":behind?"behind":"equal";
}

const place=(record,path)=>{
 const row=record.sample.find(item=>item.path===path);
 return row!==undefined?["head",row.hlc]:record.floor===""?["none",null]:["below",record.floor];
};

/** 🔬️ Compares the record `other` with the `reference` at their cuts. Equal cuts must hold equal heads (a differing root names the buckets; the paths come from the samples of both sides); a record that is ahead must hold no older head than the reference lists; a record that is behind or apart is not judged (`unsettled`). A side that does not list a path of a full sample holds a head at most as new as its floor, so a reference head newer than that floor proves the difference; a head that cannot be placed leaves the bucket as the finding. The rows are at most `maximumPaths`, sorted by path.
 * @see ./🧬️schema/🔣️.json `CompareCase` */
export function headsCompareV1(reference,other,maximumPaths=policy.maximumPaths){
 const relation=headsRelationV1(other.cursors,reference.cursors);
 if(relation==="behind"||relation==="apart")return {relation,verdict:"unsettled",buckets:[],paths:[]};
 let buckets=[];
 if(relation==="equal"){
  if(reference.root===other.root)return {relation,verdict:"same",buckets:[],paths:[]};
  const width=policy.bucketHexWidth;
  for(let at=0;at<policy.bucketCount;at++)if(reference.buckets.slice(at*width,(at+1)*width)!==other.buckets.slice(at*width,(at+1)*width))buckets.push(at);
 }
 const names=new Set(reference.sample.map(row=>row.path));
 if(relation==="equal")for(const row of other.sample)names.add(row.path);
 const paths=[];
 for(const path of [...names].sort()){
  if(relation==="equal"&&!buckets.includes(headsBucketV1(path)))continue;
  const [side,left]=place(reference,path),[kind,right]=place(other,path);
  let differs=false;
  if(relation==="equal")differs=side==="head"?(kind==="head"?left!==right:kind==="none"||left>right):(side==="none"?kind==="head":kind==="head"&&right>left);
  else differs=side==="head"&&(kind==="head"?right<left:kind==="below"&&left>right);
  if(differs)paths.push({path,reference:side==="head"?left:null,other:kind==="head"?right:null,bound:side==="below"?"reference":kind==="below"?"other":null});
 }
 return {relation,verdict:relation==="equal"||paths.length>0?"diverged":"same",buckets,paths:paths.slice(0,maximumPaths)};
}

const cutKey=cursors=>JSON.stringify(Object.keys(cursors).sort().map(origin=>[origin,cursors[origin].segment,cursors[origin].bytes]));

/** 🗳️ The record every member of a group of records at one cut is judged against: the one whose root most records share, only when at least two share it and no other root has as many; the first of them by origin. `undefined` otherwise. */
export function headsMajorityV1(group){
 const tally=new Map();
 for(const record of group)tally.set(record.root,(tally.get(record.root)??0)+1);
 const ranked=[...tally].sort((left,right)=>right[1]-left[1]||(left[0]<right[0]?-1:1));
 if(ranked.length===0||ranked[0][1]<2||(ranked.length>1&&ranked[1][1]===ranked[0][1]))return undefined;
 return [...group].sort((left,right)=>left.originId<right.originId?-1:1).find(record=>record.root===ranked[0][0]);
}

/** 🧭️ The findings of a set of records `{originId,wallMs,cursors,root,buckets,floor,sample}` at `nowMs`: records older than `freshMilliseconds` are ignored, every worker is judged against the authority record, or against the majority of the records at its own cut when there is no authority record or the cut of the worker is not settled by it; only `diverged` verdicts are returned, sorted by worker.
 * @see ./🧬️schema/🔣️.json `FindingsCase` */
export function headsFindingsV1(records,nowMs,authorities=policy.authorityOrigins,maximumPaths=policy.maximumPaths){
 const fresh=records.filter(record=>Math.abs(nowMs-record.wallMs)<=policy.freshMilliseconds).sort((left,right)=>left.originId<right.originId?-1:1),groups=new Map();
 for(const record of fresh){const key=cutKey(record.cursors);groups.set(key,[...groups.get(key)??[],record]);}
 const authority=fresh.find(record=>authorities.includes(record.originId)),out=[];
 for(const record of fresh){
  if(record===authority)continue;
  let reference=authority,against="authority",result=authority===undefined?undefined:headsCompareV1(authority,record,maximumPaths);
  if(result===undefined||result.verdict==="unsettled"){
   reference=headsMajorityV1(groups.get(cutKey(record.cursors)));against="majority";
   result=reference===undefined||reference===record?undefined:headsCompareV1(reference,record,maximumPaths);
  }
  if(result!==undefined&&result.verdict==="diverged")out.push({worker:record.originId,against,reference:reference.originId,verdict:"diverged",buckets:result.buckets,paths:result.paths});
 }
 return out;
}

/** 🚫️ Whether a path is never repaired: not a plain relative path, a lock file or inside a closed prefix. */
export function headsExcludedV1(path){
 if(typeof path!=="string"||path===""||path.startsWith("/")||path.includes("\0")||path.includes("\\")||path.split("/").some(part=>part===""||part==="."||part===".."))return true;
 return policy.excludedNames.includes(path.slice(path.lastIndexOf("/")+1))||policy.excludedPrefixes.some(prefix=>path.startsWith(prefix));
}

/** ⚖️ The verdict of the coordinator on one finding: `republish` (a `reassert-authority` request that writes its own content on the stale content of the worker) only when every condition holds, else the first reason that forbids it.
 * @see ./🧬️schema/🔣️.json `HealCase` */
export function headsHealVerdictV1(input){
 if(headsExcludedV1(input.path))return "excluded";
 if(input.relation!=="equal"&&input.relation!=="ahead")return "unsettled";
 if(input.referenceSha===null)return "no-head";
 if(input.otherSha===null)return "unknown";
 if(input.otherSha===input.referenceSha)return "same";
 if(input.file!==input.referenceSha)return "moved";
 if(input.older!=="ok")return "not-older";
 if(input.attested!=="ok")return "unattested";
 if(input.attempts>=policy.maximumAttempts)return "exhausted";
 if(input.lastMs!==null&&input.nowMs-input.lastMs<policy.cooldownMilliseconds)return "cooling";
 return "republish";
}

/** 🗣️ A typed notice in both languages. */
export function headsNoticeV1(key,params={}){
 const row=HEADS_MESSAGES_V1[key],strings=Object.fromEntries(Object.entries(params).map(([name,value])=>[name,String(value)])),fill=text=>text.replace(/\{([a-z]+)\}/gu,(whole,name)=>strings[name]??whole);
 return {key,params:strings,en:fill(row.en),de:fill(row.de)};
}

/** 📍️ The record file of an origin below the store. */
export const headsFileV1=(storeRoot,origin)=>join(storeRoot,"v1","origins",origin,policy.fileName);

const recordKeys=new Set(["version","originId","wallMs","cursors","rows","root","buckets","floor","sample"]);
const hlcPattern=/^[0-9]{13}-[0-9]{6}-[a-z0-9][a-z0-9-]{0,39}$/u;

/** 🛡️ Whether a parsed value is a closed record of `Heads` of the origin that owns it (the attest schema is the owner; this is its cheap twin for a reader that must not load a validator). */
export function headsRecordValidV1(value,origin){
 const count=item=>Number.isSafeInteger(item)&&item>=0;
 if(typeof value!=="object"||value===null||!Object.keys(value).every(key=>recordKeys.has(key))||value.version!==1||value.originId!==origin||!count(value.wallMs)||!count(value.rows))return false;
 if(typeof value.root!=="string"||!/^[0-9a-f]{16}$/u.test(value.root)||typeof value.buckets!=="string"||!/^[0-9a-f]{2048}$/u.test(value.buckets)||headsRootV1(value.buckets)!==value.root)return false;
 if(typeof value.floor!=="string"||(value.floor!==""&&!hlcPattern.test(value.floor))||typeof value.cursors!=="object"||value.cursors===null)return false;
 if(!Object.values(value.cursors).every(each=>typeof each==="object"&&each!==null&&count(each.segment)&&count(each.bytes)))return false;
 return Array.isArray(value.sample)&&value.sample.length<=policy.sampleLimit&&value.sample.every(row=>typeof row?.path==="string"&&row.path!==""&&hlcPattern.test(row.hlc));
}

/** 📚️ The records of every origin of the store that are closed, small and of their own origin, at most `maximumRecords`; unreadable or foreign files are skipped. */
export function headsReadAllV1(storeRoot){
 const records=[];
 let origins=[];
 try{origins=readdirSync(join(storeRoot,"v1","origins")).sort();}catch{return records;}
 for(const origin of origins.slice(0,policy.maximumRecords)){
  const file=headsFileV1(storeRoot,origin);
  try{
   if(!existsSync(file)||statSync(file).size>policy.maximumBytes)continue;
   const value=JSON.parse(readFileSync(file,"utf8"));
   if(headsRecordValidV1(value,origin))records.push(value);
  }catch{}
 }
 return records;
}

/** 🧾️ The contents the journals of the store hold for the heads `{path,hlc}` asked for: `Map<"path NUL hlc", {sha256,base,origin}>` read from the segments of the origin named by the hlc, whole files, at most `maximumHistoryPaths` paths. A head that is a delete or is gone from the retained segments is missing. */
export function headsResolveV1(storeRoot,heads){
 const found=new Map(),want=new Map();
 for(const head of heads.slice(0,policy.maximumHistoryPaths*2)){const origin=head.hlc.split("-").slice(2).join("-");want.set(`${head.path}\0${head.hlc}`,{...head,origin});}
 const byOrigin=new Map();
 for(const item of want.values())byOrigin.set(item.origin,[...byOrigin.get(item.origin)??[],item]);
 for(const [origin,items] of byOrigin){
  const directory=join(storeRoot,"v1","origins",origin,"segments");
  let names;try{names=readdirSync(directory).filter(name=>name.endsWith(".jsonl")).sort().reverse();}catch{continue;}
  for(const name of names){
   if(items.every(item=>found.has(`${item.path}\0${item.hlc}`)))break;
   let text;try{text=readFileSync(join(directory,name),"utf8");}catch{continue;}
   for(const item of items){
    const key=`${item.path}\0${item.hlc}`;
    if(found.has(key))continue;
    const at=text.indexOf(`"hlc":"${item.hlc}"`);
    if(at<0)continue;
    const start=text.lastIndexOf("\n",at)+1,end=text.indexOf("\n",at);
    try{const row=JSON.parse(text.slice(start,end<0?undefined:end));if(row.hlc===item.hlc&&row.path===item.path&&row.operation==="put"&&/^[0-9a-f]{64}$/u.test(row.sha256??""))found.set(key,{sha256:row.sha256,base:/^[0-9a-f]{64}$/u.test(row.base??"")?row.base:null,origin});}catch{}
   }
  }
 }
 return found;
}
