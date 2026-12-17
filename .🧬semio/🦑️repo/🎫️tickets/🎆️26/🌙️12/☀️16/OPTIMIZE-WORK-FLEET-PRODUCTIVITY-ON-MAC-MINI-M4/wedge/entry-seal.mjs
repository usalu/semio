import {createHash} from "node:crypto";
import {mkdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";

const [worktree,out]=process.argv.slice(2),module_="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree",entry=join(module_,"🔁️replica","🥾️entry"),sha=data=>createHash("sha256").update(data).digest("hex");
const names=["🟨️.mjs","🐚️.sh","🔵️.ps1"],rows=names.map(name=>({path:join(entry,name),text:readFileSync(join(worktree,entry,name),"utf8")}));
rows.push({path:join(entry,"💽️statfs","🟨️.mjs"),text:readFileSync(join(worktree,"🧰️framework","🔨️modules","🏃️process","🆓️free-space","📖️statfs-reader","🟨️.mjs"),"utf8")},{path:join(entry,"🧩️gate-closure","🟨️.mjs"),text:readFileSync(join(worktree,module_,"🔁️replica","🧷️sidecars","🕸️mesh","🧩️gate-closure","🟨️.mjs"),"utf8")});
const files=rows.map(row=>({bytes:Buffer.byteLength(row.text),executable:false,path:row.path,sha256:sha(Buffer.from(row.text))})).sort((a,b)=>a.path<b.path?-1:1);
const digest=sha(Buffer.from(JSON.stringify(files))),dir=join(out,digest);
rmSync(dir,{recursive:true,force:true});
for(const row of rows){const file=join(dir,"files",row.path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,row.text);}
writeFileSync(join(dir,"sealed.json"),JSON.stringify({createdMs:Date.now(),digest,files}));
process.stdout.write(`${JSON.stringify({digest,dir,files:files.length})}\n`);
