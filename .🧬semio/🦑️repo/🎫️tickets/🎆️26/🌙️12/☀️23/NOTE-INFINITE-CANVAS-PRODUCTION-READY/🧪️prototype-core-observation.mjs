import { readFile, writeFile, rename, rm } from "node:fs/promises";
import { createHash } from "node:crypto";
import { join } from "node:path";
import { selectedTranspileCoresV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️transpile-receipt/🟦️.ts";
import { inspectSelectedCore } from "./🧪️selected-core-manifest.mjs";
const root=new URL("./🗑️generated/site-prototype/🔌️plugin-modules/🗒️note/",import.meta.url), output=new URL("./🗑️generated/prototype-selected-core-manifest.json",import.meta.url), temporary=new URL("./🗑️generated/prototype-selected-core-manifest.tmp",import.meta.url);
const receiptBytes=await readFile(new URL("🧾️transpile.json",root)),receipt=JSON.parse(receiptBytes.toString("utf8"));
if(receipt.profile!=="prototype")throw Error("not prototype profile");
const rows=selectedTranspileCoresV1(receipt);if(rows.length!==3)throw Error("expected three selected prototype cores");
const generation={id:"prototype-transpile-receipt-observation",sha256:createHash("sha256").update(receiptBytes).digest("hex")};
const controller=new AbortController(),timer=setTimeout(()=>controller.abort(Error("time budget exceeded")),45000);let maxRss=process.memoryUsage().rss;const started=performance.now(),results=[];
try {
 for(const row of rows){
  const start=performance.now();let next=16*1024*1024;
  const result=await inspectSelectedCore({profile:"prototype",expected:{profile:"prototype",core:row.path,bytes:row.bytes,sha256:row.sha256},generation,gzipPath:new URL(row.path+".gz.bin",root),signal:controller.signal,maxCompressedBytes:64*1024*1024,maxDecodedBytes:160*1024*1024,onProgress:({compressedBytes})=>{maxRss=Math.max(maxRss,process.memoryUsage().rss);if(compressedBytes>=next){console.error("compressed bytes",row.path,compressedBytes);next+=16*1024*1024;}}});
  results.push({...result,elapsedMs:Math.round(performance.now()-start)});
 }
 const report={kind:"installed-prototype-observation",generation,receiptProfile:receipt.profile,results,elapsedMs:Math.round(performance.now()-started),sampledMaxRssBytes:maxRss};
 await writeFile(temporary,JSON.stringify(report,null,2)+"\n",{flag:"wx"});await rename(temporary,output);console.log(JSON.stringify({cores:results.length,elapsedMs:report.elapsedMs,sampledMaxRssBytes:maxRss,output:output.pathname}));
} finally {clearTimeout(timer);await rm(temporary,{force:true});}
