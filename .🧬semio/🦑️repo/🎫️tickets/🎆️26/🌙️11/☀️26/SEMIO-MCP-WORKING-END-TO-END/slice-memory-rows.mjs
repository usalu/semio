import{heapStats}from"bun:jsc";
import{readFileSync}from"node:fs";
const B="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";
const[variant,file]=process.argv.slice(2);
const MiB=1048576,live=()=>{Bun.gc(true);Bun.gc(true);const s=heapStats();return(s.heapSize+s.extraMemorySize);};
const text=readFileSync(file,"utf8");
const obs=await import(B+"👁️observation/🟨️.mjs");
const{sharedPackedRowStoreV1,createPackedRowStoreV1}=await import(B+"🧠️memory/🗜️packed-rows/🟨️.mjs");
const rt=await import(B+"👁️observation/🔢️row-table/🟨️.mjs");
let rows=JSON.parse(text);const n=rows.length;
const base=live();let keep;
if(variant==="raw"){keep=JSON.parse(text);}
if(variant==="pool"){keep=obs.shareObservationRowsV1(JSON.parse(text));}
if(variant==="packed"){const s=createPackedRowStoreV1();const ids=new Uint32Array(n);const r=JSON.parse(text);for(let i=0;i<n;i++)ids[i]=s.put(r[i].kind,r[i].path,r[i].fact);keep=[s,ids];}
if(variant==="encoded"){keep=rt.encodeAuthorityObservationsV1(rows,2**40,()=>{});}
if(variant==="none"){keep=0;}
const after=live();globalThis.keepAlive=keep;
console.log(JSON.stringify({variant,rows:n,bytesPerRow:Math.round((after-base)/n),totalMB:Math.round((after-base)/MiB)}));
globalThis.keepAlive=keep;if(variant==="packed")console.log(JSON.stringify(keep[0].stats()));
