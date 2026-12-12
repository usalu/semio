import fs from "fs";import cp from "child_process";
const a=JSON.parse(fs.readFileSync(process.argv[2],"utf8"));const pat=process.argv[3];
const blob=s=>`S:/v1/blobs/${s.slice(0,2)}/${s}`;
for(const r of a.rows.filter(r=>r.p.includes(pat))){
 fs.mkdirSync("C:/t/audit-tmp",{recursive:true});
 fs.writeFileSync("C:/t/audit-tmp/L",fs.readFileSync("C:/semio/"+r.p));
 if(r.head?.sha)fs.writeFileSync("C:/t/audit-tmp/H",fs.readFileSync(blob(r.head.sha)));
 if(r.row?.sha&&fs.existsSync(blob(r.row.sha)))fs.writeFileSync("C:/t/audit-tmp/B",fs.readFileSync(blob(r.row.sha)));
 console.log("==",r.p.slice(-70),"row",r.row?.hlc,"head",r.head?.hlc);
 for(const [x,y,n] of [["B","L","base->local"],["B","H","base->head"],["L","H","local->head"]]){if(!fs.existsSync("C:/t/audit-tmp/"+x))continue;try{const o=cp.execSync(`git diff --no-index --unified=0 --ignore-cr-at-eol C:/t/audit-tmp/${x} C:/t/audit-tmp/${y}`,{encoding:"utf8"});console.log("--",n,"identical modulo EOL");}catch(e){console.log("--",n);console.log((e.stdout||"").split("\n").slice(4,16).map(s=>s.slice(0,200)).join("\n"));}}
}
