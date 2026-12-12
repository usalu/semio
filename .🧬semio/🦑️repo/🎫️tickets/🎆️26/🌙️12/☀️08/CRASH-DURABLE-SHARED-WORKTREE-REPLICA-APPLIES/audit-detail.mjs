import fs from "fs";import cp from "child_process";
const a=JSON.parse(fs.readFileSync(process.argv[2],"utf8"));const ms=h=>Number(h.split("-")[0]);
const blob=s=>`S:/v1/blobs/${s.slice(0,2)}/${s}`;
const pick=a.rows.filter(r=>r.head&&r.head.op==="put"&&r.head.sha!==r.sha&&((r.row&&r.row.hlc!==r.head.hlc)||!r.row||r.pubBefore));
for(const r of pick){
 const L=fs.readFileSync("C:/semio/"+r.p),H=fs.existsSync(blob(r.head.sha))?fs.readFileSync(blob(r.head.sha)):null,B=r.row&&fs.existsSync(blob(r.row.sha))?fs.readFileSync(blob(r.row.sha)):null;
 fs.mkdirSync("C:/t/audit-tmp",{recursive:true});
 const w=(n,b)=>{const f="C:/t/audit-tmp/"+n;fs.writeFileSync(f,b);return f};
 const l=w("l",L),h=H&&w("h",H),b=B&&w("b",B);
 const d=(x,y)=>{try{const o=cp.execSync(`git diff --no-index --numstat "${x}" "${y}"`,{encoding:"utf8"});return o.trim()||"same"}catch(e){return (e.stdout||"").trim().split("\n")[0]}};
 console.log(r.p.slice(-80),"|",r.queued?"queued":"", "| local mtime",new Date(r.mtime).toISOString().slice(11,16),"head",new Date(ms(r.head.hlc)).toISOString().slice(11,16),r.head.hlc.split("-").pop(),"| local-vs-head:",h?d(l,h):"headblob-missing","| base-vs-head:",b&&h?d(b,h):"-","| base-vs-local:",b?d(b,l):"-","| pubBefore",r.pubBefore);
}
