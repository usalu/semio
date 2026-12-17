import {call} from "./mesh-call.mjs";
import {readFileSync,writeFileSync} from "node:fs";
const rows=JSON.parse(readFileSync("🗑️generated/held-unapplied.json","utf8")),report={};
for(const origin of ["g1-m17","g1-m14","g1-m15","g1-m03","g1-m07","g1-m20"]){
 const mine=rows.filter(r=>r.origin===origin),dirs=[...new Set(mine.map(r=>r.path.slice(0,r.path.lastIndexOf("/"))))];
 const sizes=new Map();let pending=dirs;
 while(pending.length>0){
  const batch=pending.splice(0,1000),a=await call(origin,"listing",{dirs:batch},180),res=a.answer?.result;
  if(res===undefined){console.log(origin,"fail",JSON.stringify(a).slice(0,200));break;}
  pending.push(...res.rest);
  for(const row of res.rows)if(row.error===undefined)for(const [n,k,b,m] of row.entries)sizes.set(`${row.dir}/${n}`.normalize("NFC"),[b,m]);
 }
 const c={sameSize:0,diffSize:0,gone:0};const ex={diff:[],gone:[]};
 for(const r of mine){const s=sizes.get(r.path.normalize("NFC"));
  if(s===undefined){c.gone++;ex.gone.push(r.path.slice(-80));}
  else if(r.bytes!==null&&s[0]===r.bytes)c.sameSize++;
  else{c.diffSize++;ex.diff.push([r.path.slice(-70),r.bytes,s[0]]);}}
 report[origin]={n:mine.length,...c,ex:{diff:ex.diff.slice(0,6),gone:ex.gone.slice(0,6)}};console.log(origin,JSON.stringify(report[origin]));
}
