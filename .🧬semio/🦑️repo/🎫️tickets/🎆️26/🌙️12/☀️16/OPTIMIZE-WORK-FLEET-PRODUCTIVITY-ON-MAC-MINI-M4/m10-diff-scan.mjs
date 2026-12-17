import {existsSync,readFileSync,readdirSync,writeFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {join} from "node:path";
import {call} from "./mesh-call.mjs";
const root="/Users/ueli/Documents/semio",here=import.meta.dirname,out=join(here,"🗑️generated"),plan=JSON.parse(readFileSync(join(out,"g1-m10.plan.json"),"utf8"));
const since=new Date("2026-12-17T12:00:00+01:00").getTime();
const wanted=plan.differing.filter(f=>f.mtimeMs>=since).map(f=>f.path);
const seg=join("/Users/Shared/semio-store/v1/origins/g1-m10/segments"),puts=new Set();
for(const f of readdirSync(seg))for(const line of readFileSync(join(seg,f),"utf8").split("\n")){if(!line.includes('"put"'))continue;try{const e=JSON.parse(line);if(e.operation==="put")puts.add(e.sha256);}catch{}}
const rows=[];let queue=wanted.slice();
while(queue.length>0){
 const a=await call("g1-m10","read",{paths:queue.splice(0,200)},240),r=a.answer?.result;
 if(r===undefined)throw Error(JSON.stringify(a).slice(0,300));
 for(const row of r.rows)rows.push(row.error?{path:row.path,error:row.error}:{path:row.path,sha256:row.sha256,mtimeMs:row.mtimeMs,base64:row.base64});
 queue.unshift(...r.rest);
}
const sha=p=>{try{return createHash("sha256").update(readFileSync(p)).digest("hex");}catch{return null;}};
const res=[];
for(const row of rows){
 if(row.error){res.push({path:row.path,cls:"error:"+row.error});continue;}
 const cur=sha(join(root,...row.path.split("/")));
 const cls=cur===row.sha256?"same":puts.has(row.sha256)?"m10-put":"unpublished";
 res.push({path:row.path,cls,sha256:row.sha256,mtimeMs:row.mtimeMs,cur,...(cls==="unpublished"?{base64:row.base64}:{})});
}
writeFileSync(join(out,"diff-scan.json"),JSON.stringify(res));
const tally={};for(const r of res)tally[r.cls]=(tally[r.cls]??0)+1;console.log(wanted.length,JSON.stringify(tally));
