import fs from "fs";import crypto from "crypto";
const R=1797010464474,SINCE=R-8*3600*1000,store="S:/v1/origins/";
const evs=new Map();const mine=[];let read=0;
for(const o of fs.readdirSync(store)){const dir=store+o+"/segments/";if(!fs.existsSync(dir))continue;
 const files=fs.readdirSync(dir).filter(f=>/^\d+\.jsonl$/.test(f)).sort().reverse();
 for(const f of files){const st=fs.statSync(dir+f);if(st.mtimeMs<SINCE)break;if(st.size>200e6)continue;read++;
  for(const l of fs.readFileSync(dir+f,"utf8").split("\n")){if(!l.startsWith("{"))continue;let e;try{e=JSON.parse(l)}catch{continue}const ms=Number(e.hlc.split("-")[0]);if(ms<SINCE||typeof e.path!=="string"||e.path.startsWith(".git/")||e.path.startsWith(".cache/"))continue;
   e.origin=o;if(o==="g1-m05"&&ms>R){mine.push(e);continue}
   const a=evs.get(e.path);if(!a)evs.set(e.path,[e]);else a.push(e);}}}
const latest=new Map();for(const e of mine){const c=latest.get(e.path);if(!c||e.hlc>c.hlc)latest.set(e.path,e)}
const out={segmentsRead:read,paths:latest.size,shadowed:0,newPath:0,ontop:0,staleBase:0,rows:[]};
const sha=p=>{try{return crypto.createHash("sha256").update(fs.readFileSync("C:/semio/"+p)).digest("hex")}catch{return null}};
for(const [p,E] of latest){
 if(E.base==null){out.newPath++;continue}
 const others=(evs.get(p)||[]).sort((a,b)=>a.hlc<b.hlc?-1:1);const T=others[others.length-1];
 const Tbefore=[...others].reverse().find(x=>x.hlc<E.hlc);
 if(T&&T.hlc>E.hlc){out.shadowed++;continue}
 const kind=Tbefore&&Tbefore.sha256!==E.base&&E.base!==undefined&&Tbefore.operation==="put"?"stale-base":"on-top";
 out[kind==="stale-base"?"staleBase":"ontop"]++;
 const local=sha(p);
 out.rows.push({p,kind,Ehlc:E.hlc,Eop:E.operation,Esha:E.sha256?.slice(0,8),base:E.base?.slice(0,8),Tbefore:Tbefore?{hlc:Tbefore.hlc,o:Tbefore.origin,sha:Tbefore.sha256?.slice(0,8)}:null,localEqE:local===E.sha256});
}
fs.writeFileSync(process.argv[2],JSON.stringify(out));
const {rows,...s}=out;console.log(JSON.stringify(s));
