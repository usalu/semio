export const COMPACT_RESULT_ENV_V1='SEMIO_DISK_COMPACT_RESULT_NONCE';
export const COMPACT_RESULT_PREFIX_V1='semio-idle-compaction-result-v1 ';
const MAXIMUM_BYTES=16384;
const object=(value:unknown):value is Record<string,unknown>=>typeof value==='object'&&value!==null&&!Array.isArray(value);
const safe=(value:unknown):value is number=>typeof value==='number'&&Number.isSafeInteger(value)&&value>=0;
export type CompactOutcomeV1='reclaimed'|'futile'|'failed';
export type CompactTransportV1=Readonly<{nonce:string;receipt:unknown}>;
export function compactResultCaptureV1(nonce:string){
 let count=0,receipt:unknown;
 return Object.freeze({line(line:string):boolean{
  if(!line.startsWith(COMPACT_RESULT_PREFIX_V1))return false;
  count++;
  if(count===1&&Buffer.byteLength(line)<=MAXIMUM_BYTES)try{receipt=JSON.parse(line.slice(COMPACT_RESULT_PREFIX_V1.length));}catch{}
  return true;
 },finish():CompactTransportV1|undefined{return count===1&&receipt!==undefined?{nonce,receipt}:undefined;}});
}
export function compactResultOutcomeV1(input:Readonly<{transport:CompactTransportV1|undefined;image:string|undefined;usefulBytes:number}>):CompactOutcomeV1{
 const t=input.transport,r=t?.receipt;
 if(!t||!object(r)||Object.keys(r).sort().join(',')!=='entries,kind,nonce,version'||r.version!==1||r.kind!=='semio.cache.idle-compaction-result'||!/^[a-f0-9]{32}$/.test(t.nonce)||r.nonce!==t.nonce||!Array.isArray(r.entries)||r.entries.length>16||!safe(input.usefulBytes)||input.usefulBytes===0)return 'failed';
 const ids=new Set<string>();let selected:Record<string,unknown>|undefined;
 for(const row of r.entries){
  if(!object(row)||typeof row.image!=='string'||!/^[a-z][a-z0-9-]{0,31}$/.test(row.image)||ids.has(row.image)||typeof row.scope!=='string'||!['image','partition'].includes(row.scope)||typeof row.result!=='string'||!['compacted','busy','not-due','too-soon','failed'].includes(row.result))return 'failed';
  ids.add(row.image);const keys=Object.keys(row).sort().join(',');
  if(row.result==='compacted'){if(keys!=='afterBytes,beforeBytes,image,result,scope'||!safe(row.beforeBytes)||!safe(row.afterBytes))return 'failed';}
  else if(keys!=='image,result,scope')return 'failed';
  if(row.image===input.image)selected=row;
 }
 if(!selected||selected.scope!=='image'||selected.result==='failed')return 'failed';
 if(selected.result!=='compacted')return 'futile';
 if(!safe(selected.beforeBytes)||!safe(selected.afterBytes))return 'failed';
 return Math.max(0,selected.beforeBytes-selected.afterBytes)>=input.usefulBytes?'reclaimed':'futile';
}
