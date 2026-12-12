import fs from "fs";
const a=JSON.parse(fs.readFileSync(process.argv[2],"utf8"));const slack=120000;
const ms=h=>Number(h.split("-")[0]);const c={},ex={};
const put=(k,r)=>{c[k]=(c[k]||0)+1;(ex[k]??=[]).push(r)};
for(const r of a.rows){
 if(!r.head){put(r.row?"row-no-head":"new-no-head",r);continue;}
 if(r.head.op==="delete"){put(r.mtime>ms(r.head.hlc)+slack?"head-deleted/local-newer":"head-deleted/local-older",r);continue;}
 if(r.head.sha===r.sha){put("identical",r);continue;}
 const hms=ms(r.head.hlc),newer=r.mtime>hms-slack;
 if(!r.row){put(r.queued?"nobase/queued":"nobase/not-queued",r);continue;}
 if(r.row.hlc===r.head.hlc){put(newer?(r.pubBefore?"on-head/local-newer/published-before":"on-head/local-newer"):(r.pubBefore?"on-head/local-OLDER/published-before":"on-head/local-OLDER/never-published"),r);continue;}
 put(r.queued?(newer?"head-ahead/queued/local-newer":"head-ahead/queued/local-older"):(newer?"head-ahead/notqueued/local-newer":"head-ahead/notqueued/local-older"),r);
}
console.log(JSON.stringify(c,null,1));
for(const k of Object.keys(ex)){if(["identical"].includes(k))continue;console.log("##",k);for(const r of ex[k].slice(0,6))console.log(" ",r.p.slice(-90),new Date(r.mtime).toISOString().slice(5,16),"head",r.head?.hlc?.slice(0,13)&&new Date(ms(r.head.hlc)).toISOString().slice(5,16),r.head?.hlc.split("-").pop(),"row",r.row?.hlc?.slice(0,13)&&new Date(ms(r.row.hlc)).toISOString().slice(5,16));}
console.log("gone",JSON.stringify(a.gone,null,0).slice(0,1500));
