import {call} from "./mesh-call.mjs";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,readdirSync,renameSync,statSync,writeFileSync,chmodSync} from "node:fs";
import {dirname,join} from "node:path";
const root="/Users/ueli/Documents/semio",store="/Users/Shared/semio-store/v1",apply=process.argv[2]==="apply";
const rows=JSON.parse(readFileSync("🗑️generated/held-recover.json","utf8"));
const latest=new Map();for(const r of rows){const k=`${r.origin}\0${r.path}`;if(!latest.has(k)||latest.get(k).hlc<r.hlc)latest.set(k,r);}
const byPath=new Map();for(const r of latest.values()){const o=byPath.get(r.path);if(o===undefined||o.hlc<r.hlc)byPath.set(r.path,r);}
const events=new Map();
for(const origin of readdirSync(join(store,"origins")))for(const f of existsSync(join(store,"origins",origin,"segments"))?readdirSync(join(store,"origins",origin,"segments")):[])
 for(const line of readFileSync(join(store,"origins",origin,"segments",f),"utf8").split("\n")){if(!line.includes('"put"'))continue;try{const e=JSON.parse(line);if(e.operation==="put")events.set(e.hlc,e);}catch{}}
const sha=p=>{try{return createHash("sha256").update(readFileSync(p)).digest("hex");}catch{return null;}};
const sizes=new Map();
for(const origin of new Set([...byPath.values()].map(r=>r.origin))){
 const mine=[...byPath.values()].filter(r=>r.origin===origin);let pending=[...new Set(mine.map(r=>r.path.slice(0,r.path.lastIndexOf("/"))))];const got=new Map();
 while(pending.length>0){const a=await call(origin,"listing",{dirs:pending.splice(0,1000)},180),res=a.answer?.result;if(res===undefined)throw Error(`listing ${origin}`);pending.push(...res.rest);for(const row of res.rows)if(row.error===undefined)for(const [n,k,b,m] of row.entries)got.set(`${row.dir}/${n}`.normalize("NFC"),[b,m]);}
 sizes.set(origin,got);
}
const tally={candidates:byPath.size,senderChanged:0,headMoved:0,locallyEdited:0,noBlob:0,written:0},out=[];
for(const r of byPath.values()){
 if(r.path.endsWith("Cargo.lock")||r.path.startsWith(".git/")||r.path.startsWith(".cache/"))continue;
 const e=events.get(r.hlc),file=join(root,r.path),blob=join(store,"blobs",r.sha256.slice(0,2),r.sha256),size=sizes.get(r.origin).get(r.path.normalize("NFC"));
 if(e===undefined||!existsSync(blob)){tally.noBlob++;continue;}
 if(size===undefined||size[0]!==e.bytes){tally.senderChanged++;continue;}
 if(sha(file)!==r.head){tally.headMoved++;continue;}
 out.push({path:r.path,origin:r.origin,sha256:r.sha256,head:r.head,hlc:r.hlc});
 if(apply){const tmp=`${file}.${process.pid}.held-republish`;writeFileSync(tmp,readFileSync(blob));if(e.executable)chmodSync(tmp,0o755);renameSync(tmp,file);tally.written++;}
}
writeFileSync(`🗑️generated/held-republish-${apply?"applied":"plan"}.json`,JSON.stringify({tally,out},null,0));
console.log(JSON.stringify(tally),out.length);
