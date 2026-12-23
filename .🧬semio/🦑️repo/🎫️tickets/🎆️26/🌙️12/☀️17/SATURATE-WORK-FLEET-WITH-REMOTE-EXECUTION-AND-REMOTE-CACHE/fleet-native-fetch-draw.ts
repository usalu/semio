import {mkdirSync,writeFileSync,existsSync,readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {dirname,join} from "node:path";
const out=process.argv[2]!;
const B="✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing",A=`${B}/🏅️standards/🔖️1/🪆️subsets/✳️any`,C=`${B}/✏️editor/🪆️1-any/🎮️commands`;
const roots=[`${C}/✋️canvas-gesture`,`${C}/🖼️canvas-window`,`${A}/✏️editor/📎️clipboard-jobs`,`${A}/✏️editor/🧵️region-jobs`,`${A}/🎨️paint`,`${A}/🧬️schema/📢️fault-notices`,`${A}/🧬️schema/🧱️geometry-base`,`${A}/🧬️schema/🧱️scene-core`,`${A}/🧱️shapes`];
const call=(verb:string,input:unknown)=>{const r=Bun.spawnSync(["repo","fleet","mesh","call","g1-m10",verb,"--input=-","--json"],{stdin:Buffer.from(JSON.stringify(input)),stderr:"pipe"});const line=r.stdout.toString().split("\n").find(l=>l.startsWith("{"));if(!line)throw new Error(`${verb}: ${r.exitCode} ${r.stderr.toString().slice(-500)}`);const j=JSON.parse(line.replace(/Run \d{8}T.*$/,""));if(!j.ok)throw new Error(line.slice(0,800));return j.result;};
const files:string[]=[];let dirs=[...roots];
while(dirs.length){const res=call("listing",{dirs:dirs.splice(0,8)});for(const row of res.rows)for(const [name,kind] of row.entries)(kind==="d"?dirs:files).push(`${row.dir}/${name}`);dirs.push(...res.rest);if(res.truncated.length)throw new Error("truncated "+res.truncated);}
const report:any[]=[];let todo=[...files];
while(todo.length){const res=call("read",{paths:todo.splice(0,16)});for(const row of res.rows){if(!row.base64&&row.bytes!==0){report.push({path:row.path,refused:row});continue;}const buf=Buffer.from(row.base64??"","base64");const sha=createHash("sha256").update(buf).digest("hex");if(sha!==row.sha256||buf.length!==row.bytes)throw new Error("mismatch "+row.path);mkdirSync(dirname(join(out,row.path)),{recursive:true});writeFileSync(join(out,row.path),buf);const live=existsSync(row.path)?createHash("sha256").update(readFileSync(row.path)).digest("hex"):null;report.push({path:row.path,bytes:row.bytes,mtimeMs:row.mtimeMs,sha,live:live===null?"missing":live===sha?"same":"differs",liveMtimeMs:live?Bun.file(row.path).lastModified:null});}todo.push(...(res.rest??[]));}
writeFileSync(join(out,"report.json"),JSON.stringify(report,null,1));
const by=(k:string)=>report.filter(r=>r.live===k);
console.log("files",files.length,"missing",by("missing").length,"same",by("same").length,"differs",by("differs").length,"refused",report.filter(r=>r.refused).length);
for(const r of report) console.log(r.live??"REFUSED",r.bytes,r.path.replace(B+"/",""));
