const fs=require('fs');const path=require('path');const crypto=require('crypto');const assert=require('assert').strict;const Ajv=require('ajv');
const fixture=JSON.parse(fs.readFileSync(path.join(__dirname,'checkpoint-catchup-window-cases.json'),'utf8'));
const digest={type:'string',pattern:'^[a-f0-9]{64}(?![\\s\\S])'},count={type:'integer',minimum:0,maximum:999999999999},size={type:'integer',minimum:1,maximum:8388608};
const object=(required,properties)=>({type:'object',additionalProperties:false,required,properties});
const schema=object(['start','head','segments','contents'],{start:object(['segment','bytes'],{segment:count,bytes:{type:'integer',minimum:0,maximum:8388608}}),head:object(['segment','bytes','events','segmentSha256'],{segment:count,bytes:size,events:size,segmentSha256:digest}),segments:{type:'array',maxItems:128,items:object(['segment','bytes','sha256'],{segment:count,bytes:size,sha256:digest})},contents:{type:'object',additionalProperties:{type:'string'}}});
const validate=new Ajv({allErrors:true,strict:false}).compile(schema),sha=data=>crypto.createHash('sha256').update(data).digest('hex');
function decide(data,cancel){
 if(!validate(data)||cancel)return false;const {start,head,segments,contents}=data,distance=head.segment-start.segment;
 if(distance<0||distance>128||segments.length!==distance)return false;let total=head.bytes;
 for(let i=0;i<segments.length;i++){if(segments[i].segment!==start.segment+i)return false;total+=segments[i].bytes;}if(total>64*1024*1024)return false;
 for(const row of [...segments,{segment:head.segment,bytes:head.bytes,sha256:head.segmentSha256}]){
  if(typeof contents[row.segment]!=='string')return false;const bytes=Buffer.from(contents[row.segment]);const cursor=row.segment===start.segment?start.bytes:0;
  if(bytes.length!==row.bytes||cursor>bytes.length||cursor>0&&bytes[cursor-1]!==10||bytes.at(-1)!==10||sha(bytes)!==row.sha256)return false;
  let line=0;for(const byte of bytes){line++;if(line>65536)return false;if(byte===10)line=0;}
  if(row.segment===head.segment&&bytes.filter(byte=>byte===10).length!==head.events)return false;
 }
 return true;
}
for(const row of fixture.cases){const data=structuredClone(fixture.baseline);for(const edit of row.changes){const tokens=edit.path.split('/').slice(1),key=tokens.pop();let target=data;for(const token of tokens)target=target[token];target[key]=edit.value;}assert.equal(decide(data,Boolean(row.cancel)),row.valid,row.name);}
console.log(`${fixture.cases.length} independent AJV/Node byte-window cases passed; no production reader used`);
