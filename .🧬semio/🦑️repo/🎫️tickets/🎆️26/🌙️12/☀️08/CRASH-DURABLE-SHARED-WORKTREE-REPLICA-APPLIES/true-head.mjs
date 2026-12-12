import fs from "fs";
const a=JSON.parse(fs.readFileSync(process.argv[2],"utf8"));const R=1797010464474,store="S:/v1/origins/",ms=h=>Number(h.split("-")[0]);
const want=new Set(a.rows.filter(r=>r.head).map(r=>r.p));const T=new Map();const lastM05=new Map();
for(const o of fs.readdirSync(store)){const dir=store+o+"/segments/";if(!fs.existsSync(dir))continue;for(const f of fs.readdirSync(dir).filter(f=>/^\d+\.jsonl$/.test(f)).sort().reverse()){if(fs.statSync(dir+f).mtimeMs<Date.now()-30*3600e3)break;for(const l of fs.readFileSync(dir+f,"utf8").split("\n")){if(!l.startsWith("{"))continue;let e;try{e=JSON.parse(l)}catch{continue}if(!want.has(e.path))continue;
 if(o==="g1-m05"&&ms(e.hlc)>R){const c=lastM05.get(e.path);if(!c||e.hlc>c.hlc)lastM05.set(e.path,e);continue}
 const c=T.get(e.path);if(!c||e.hlc>c.hlc)T.set(e.path,{...e,origin:o});}}}
const cls={},rows=[];
for(const r of a.rows){if(!r.head)continue;const t=T.get(r.p);let k;
 if(!t){k="no-true-head";}else if(t.operation==="delete")k="true-head-deleted";else if(t.sha256===r.sha)k="equals-true-head";else k=r.mtime>ms(t.hlc)+120000?"genuine-newer-than-true-head":"STALE-older-than-true-head";
 cls[k]=(cls[k]||0)+1;rows.push({p:r.p,k,t:t&&{hlc:t.hlc,sha:t.sha256,o:t.origin},m05refused:lastM05.get(r.p)?.hlc??null,mtime:r.mtime});}
fs.writeFileSync(process.argv[3],JSON.stringify(rows));console.log(JSON.stringify(cls));
for(const r of rows.filter(r=>r.k!=="genuine-newer-than-true-head"&&r.k!=="equals-true-head"))console.log(r.k,r.p.slice(-80));
