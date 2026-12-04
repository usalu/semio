import {createHash} from "node:crypto";
import {lstat} from "node:fs/promises";
import {basename} from "node:path";
import {readAdmissionMemoV1,ownersOfAdmissionMemoV1,type StoredAdmissionMemoV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🧠️admission-memo/🟦️.ts";

const path=process.argv[2]!;
const scope=basename(path,".admission.json");
const stamp=async()=>{const {dev,ino,size,mtimeNs,ctimeNs}=await lstat(path,{bigint:true});return {id:[dev,ino,size,mtimeNs,ctimeNs].join(":"),bytes:Number(size)};};
const before=await stamp();
const first=await readAdmissionMemoV1(path,scope,()=>true);
if(!first)throw Error("Expected the local sealed admission memo");
const known=new Set<string>();
for await(const owner of ownersOfAdmissionMemoV1(first))known.add(owner.suffix);
const digest=(memo:StoredAdmissionMemoV1)=>{
 const hash=createHash("sha256").update(JSON.stringify(memo.admission));
 for(const row of memo.observations)hash.update(JSON.stringify(row));
 return hash.digest("hex");
};
const measures=[];
for(let sample=0;sample<3;sample++){
 const started=performance.now();
 const second=await readAdmissionMemoV1(path,scope,entry=>entry.format===first.format);
 if(!second)throw Error("Expected the same local memo");
 let reseeded=0;
 for await(const owner of ownersOfAdmissionMemoV1(second,known))reseeded++;
 if(reseeded!==0)throw Error("The known owner set changed");
 const readMs=performance.now()-started;
 const beforeDigest=digest(second);
 const retainedStarted=performance.now(),afterDigest=digest(first),retainedScanMs=performance.now()-retainedStarted;
 if(beforeDigest!==afterDigest)throw Error("Observation order or claims changed");
 measures.push({readMs,retainedScanMs,digest:afterDigest});
}
const after=await stamp();
if(before.id!==after.id)throw Error("The measured memo moved");
console.log(JSON.stringify({bytes:after.bytes,ownerQuestions:known.size,observations:first.observations.length,measures}));
