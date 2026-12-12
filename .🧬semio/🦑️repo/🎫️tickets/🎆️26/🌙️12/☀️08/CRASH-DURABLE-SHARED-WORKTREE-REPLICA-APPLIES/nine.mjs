import fs from "fs";import cp from "child_process";
const o=JSON.parse(fs.readFileSync("🗑️generated/retired-puts.json"));const ms=h=>Number(h.split("-")[0]);
const store="S:/v1/origins/";
// reload T full sha for the 9
const want=new Map();for(const r of o.rows){let mt=null;try{mt=fs.statSync("C:/semio/"+r.p).mtimeMs}catch{}const tb=r.Tbefore?ms(r.Tbefore.hlc):0;if(mt!==null&&r.localEqE&&r.Tbefore&&mt+120000<tb)want.set(r.p,{...r,mt});}
const found=new Map();
for(const og of fs.readdirSync(store)){const dir=store+og+"/segments/";if(!fs.existsSync(dir))continue;for(const f of fs.readdirSync(dir).filter(f=>/^\d+\.jsonl$/.test(f)).sort().reverse()){if(fs.statSync(dir+f).mtimeMs<Date.now()-12*3600e3)break;for(const l of fs.readFileSync(dir+f,"utf8").split("\n")){if(!l.startsWith("{"))continue;let e;try{e=JSON.parse(l)}catch{continue}if(!want.has(e.path))continue;if(og==="g1-m05"&&ms(e.hlc)>1797010464474)continue;const c=found.get(e.path);if(!c||e.hlc>c.hlc)found.set(e.path,{...e,origin:og});}}}
fs.mkdirSync("C:/t/audit-tmp",{recursive:true});
const res=[];
for(const [p,r] of want){const T=found.get(p);if(!T){console.log("no T",p);continue}
 const blob=`S:/v1/blobs/${T.sha256.slice(0,2)}/${T.sha256}`;fs.writeFileSync("C:/t/audit-tmp/T",fs.readFileSync(blob));fs.writeFileSync("C:/t/audit-tmp/L",fs.readFileSync("C:/semio/"+p));
 let d="";try{d=cp.execSync("git diff --no-index --numstat --ignore-cr-at-eol C:/t/audit-tmp/L C:/t/audit-tmp/T",{encoding:"utf8"})}catch(e){d=(e.stdout||"").split("\n")[0]}
 console.log(p.slice(-62).padEnd(62),"T",T.origin,T.operation,new Date(ms(T.hlc)).toISOString().slice(11,16),"local mt",new Date(r.mt).toISOString().slice(11,16),"| L->T",d.trim().split("\t").slice(0,2).join("/")||"same");
 res.push({p,T:{hlc:T.hlc,sha:T.sha256,op:T.operation,origin:T.origin}});}
fs.writeFileSync("🗑️generated/nine.json",JSON.stringify(res));
