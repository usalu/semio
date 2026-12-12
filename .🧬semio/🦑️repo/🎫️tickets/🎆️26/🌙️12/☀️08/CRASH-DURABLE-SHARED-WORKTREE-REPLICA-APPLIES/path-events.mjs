import fs from "fs";import crypto from "crypto";
const p=process.argv[2],R=1797010464474,store="S:/v1/origins/";const rows=[];
for(const o of fs.readdirSync(store)){const dir=store+o+"/segments/";if(!fs.existsSync(dir))continue;for(const f of fs.readdirSync(dir).filter(f=>/^\d+\.jsonl$/.test(f)).sort().reverse()){if(fs.statSync(dir+f).mtimeMs<Date.now()-20*3600e3)break;for(const l of fs.readFileSync(dir+f,"utf8").split("\n")){if(!l.includes(p.slice(-40)))continue;let e;try{e=JSON.parse(l)}catch{continue}if(e.path===p)rows.push({o,...e});}}}
rows.sort((a,b)=>a.hlc<b.hlc?-1:1);
const local=crypto.createHash("sha256").update(fs.readFileSync("C:/semio/"+p)).digest("hex");
for(const r of rows)console.log(new Date(Number(r.hlc.split("-")[0])).toTimeString().slice(0,8),r.o,r.operation,r.sha256?.slice(0,8),"base",r.base?.slice(0,8)??"-",Number(r.hlc.split("-")[0])>R&&r.o==="g1-m05"?"POST-RETIRE(refused by new receivers)":"");
console.log("local",local.slice(0,8),new Date(fs.statSync("C:/semio/"+p).mtimeMs).toTimeString().slice(0,8));
