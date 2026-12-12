export function compactAttributionV1({receipt,nonce,image,rawBytes,usefulBytes,exitCode,termination}) {
 const raw=Number.isSafeInteger(rawBytes)&&rawBytes>=0?rawBytes:0;
 if(termination==='cancelled'||termination==='escalated')return {outcome:termination,rawBytes:raw,attributedBytes:0};
 const bad=()=>({outcome:'failed',rawBytes:raw,attributedBytes:0});
 if(exitCode!==0||!receipt||typeof receipt!=='object'||Array.isArray(receipt)||Object.keys(receipt).sort().join(',')!=='entries,kind,nonce,version'||receipt.version!==1||receipt.kind!=='semio.cache.idle-compaction-result'||!/^[a-f0-9]{32}$/.test(nonce)||receipt.nonce!==nonce||!Array.isArray(receipt.entries)||receipt.entries.length>16||!Number.isSafeInteger(usefulBytes)||usefulBytes<=0)return bad();
 const ids=new Set();
 for(const row of receipt.entries){
  if(!row||typeof row!=='object'||Array.isArray(row)||!/^[a-z][a-z0-9-]{0,31}$/.test(row.image)||ids.has(row.image)||!['image','partition'].includes(row.scope)||!['compacted','busy','not-due','too-soon','failed'].includes(row.result))return bad();
  ids.add(row.image);
  const keys=Object.keys(row).sort().join(',');
  if(row.result==='compacted'){if(keys!=='afterBytes,beforeBytes,image,result,scope'||!Number.isSafeInteger(row.beforeBytes)||row.beforeBytes<0||!Number.isSafeInteger(row.afterBytes)||row.afterBytes<0)return bad();}
  else if(keys!=='image,result,scope')return bad();
 }
 const row=receipt.entries.find(item=>item.image===image);
 if(!row||row.scope!=='image'||row.result==='failed')return bad();
 const attributed=row.result==='compacted'?Math.max(0,row.beforeBytes-row.afterBytes):0;
 return {outcome:attributed>=usefulBytes?'reclaimed':'futile',rawBytes:raw,attributedBytes:attributed};
}
