const fs=require('fs');const path=require('path');const crypto=require('crypto');const assert=require('assert').strict;const Ajv=require('ajv');
const fixture=JSON.parse(fs.readFileSync(path.join(__dirname,'checkpoint-companions-cases.json'),'utf8'));
const item={type:'object',additionalProperties:false,required:['origin','segment','bytes','sha256','disposition'],properties:{origin:{type:'string',pattern:'^[a-z0-9][a-z0-9-]{0,39}(?![\\s\\S])'},segment:{type:'string',pattern:'^[0-9]{12}\\.jsonl(?![\\s\\S])'},bytes:{type:'integer',minimum:26,maximum:65536},sha256:{type:'string',pattern:'^[a-f0-9]{64}(?![\\s\\S])'},disposition:{const:'preserve'}}};
const validate=new Ajv({allErrors:true,strict:false}).compile({type:'object',additionalProperties:false,properties:{companions:{type:'array',minItems:1,maxItems:128,items:item}}});
function allowed(document,roster){
 const field=Object.hasOwn(document,'companions')?{companions:document.companions}:{};if(!validate(field))return false;
 const seen=new Set(),origins=new Set(roster);if(origins.size!==roster.length)return false;let total=0;
 for(const row of field.companions??[]){const key=row.origin+'\0'+row.segment,head=document.heads[row.origin];if(!origins.has(row.origin)||seen.has(key)||head?.kind!=='head'||!Number.isSafeInteger(head.segment)||Number(row.segment.slice(0,12))>head.segment)return false;seen.add(key);total+=row.bytes;}
 return total<=4*1024*1024;
}
function get(obj,pointer){return pointer.split('/').slice(1).reduce((value,key)=>value[key],obj);}
let multiDocument;for(const row of fixture.cases){const data=structuredClone(fixture.baseline);for(const edit of row.changes){const tokens=edit.path.split('/').slice(1),key=tokens.pop();let target=data;for(const token of tokens)target=target[token];if(edit.op==='remove')delete target[key];else if(edit.op==='set')target[key]=edit.value;else if(edit.op==='copy')target[key]=structuredClone(get(data,edit.from));else throw Error('fixture op');}assert.equal(allowed(data.document,data.roster),row.valid,row.name);if(row.name==='multiple-origin-order')multiDocument=data.document;}
for(const row of fixture.limits){const data=structuredClone(fixture.baseline);data.document.companions=Array.from({length:row.count},(_,i)=>({origin:'g1-m10',segment:String(i).padStart(12,'0')+'.jsonl',bytes:row.bytesEach,sha256:'a'.repeat(64),disposition:'preserve'}));assert.equal(allowed(data.document,data.roster),row.valid,row.name);}
const cmp=(a,b)=>a<b?-1:a>b?1:0;
function material(doc){const heads=Object.keys(doc.heads).sort(cmp).map(origin=>{const h=doc.heads[origin];return h.kind==='empty'?[origin,'empty']:[origin,'head',h.sha256,h.segmentSha256,h.segment,h.bytes,h.events,h.hlc];});const companions=[...(doc.companions??[])].sort((a,b)=>cmp(a.origin,b.origin)||cmp(a.segment,b.segment)).map(r=>[r.origin,r.segment,r.bytes,r.sha256,r.disposition]);return JSON.stringify([doc.version,doc.group,doc.authority,doc.origin,doc.ownerGeneration,doc.rosterEpoch,doc.policyDigest,doc.nonce,doc.issuedAtMs,doc.expiresAtMs,[doc.snapshot.sha256,doc.snapshot.bytes],heads,companions]);}
const sha=text=>crypto.createHash('sha256').update(text).digest('hex');const doc=structuredClone(fixture.baseline.document),reordered=structuredClone(doc);reordered.companions.reverse();
assert.equal(material(doc),material(reordered));assert.equal(sha(material(doc)),fixture.signatureVectors.orderedSha256);
const absent=structuredClone(doc);delete absent.companions;assert.equal(sha(material(absent)),fixture.signatureVectors.absentSha256);
const empty=structuredClone(absent);empty.companions=[];assert.equal(material(empty),material(absent));assert(!allowed(empty,fixture.baseline.roster));
assert.equal(sha(material(multiDocument)),fixture.signatureVectors.multiOriginSha256);const multiReverse=structuredClone(multiDocument);multiReverse.companions.reverse();assert.equal(material(multiDocument),material(multiReverse));
for(const field of ['origin','segment','bytes','sha256','disposition']){const changed=structuredClone(doc);changed.companions[0][field]=field==='bytes'?4097:changed.companions[0][field]+'x';assert.notEqual(material(doc),material(changed),field);}
console.log(`${fixture.cases.length} cases, ${fixture.limits.length} budgets and independent canonical vectors passed; no signature or filesystem sidecar read`);
