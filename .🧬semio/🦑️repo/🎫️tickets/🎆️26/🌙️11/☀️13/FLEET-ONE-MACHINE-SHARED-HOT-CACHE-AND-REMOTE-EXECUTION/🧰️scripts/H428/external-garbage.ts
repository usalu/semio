import{readFileSync,writeFileSync}from"node:fs";
const MiB=1048576,file="/tmp/semio-h428-blob.json";
writeFileSync(file,JSON.stringify({rows:Array.from({length:20000},(_,i)=>({kind:"file",path:"/a/b/c/"+i+"/x.ts",fact:{size:i,sha256:"ab".repeat(32)}}))}));
const mb=()=>{const u=process.memoryUsage();return{heap:Math.round(u.heapUsed/MiB),external:Math.round(u.external/MiB),rss:Math.round(u.rss/MiB)};};
const keep:unknown[]=[];
console.log("start",JSON.stringify(mb()));
for(let round=0;round<6;round++){
 for(let at=0;at<60;at++){const text=readFileSync(file,"utf8"),value=JSON.parse(text);if(at%20===0)keep.push(value.rows[0]);void text.slice(10,5000000);}
 console.log("round",round,"before gc",JSON.stringify(mb()));
}
const t0=performance.now();Bun.gc(true);Bun.shrink?.();
console.log("after gc(true)+shrink",JSON.stringify(mb()),"pause ms",Math.round(performance.now()-t0));
