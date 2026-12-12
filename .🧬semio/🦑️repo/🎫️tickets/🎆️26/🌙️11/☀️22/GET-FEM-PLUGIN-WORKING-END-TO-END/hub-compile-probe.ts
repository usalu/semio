import {loadLocal,localPathsV1,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
import {createHash} from "node:crypto";import {readdirSync,statSync,readFileSync} from "node:fs";import {join} from "node:path";
const prefix=process.argv[2]!;const paths=localPathsV1("C:/semio"),tables=tablesV1();await loadLocal(paths,tables,"read");const {manifest,book,queue}=tables;
const q=new Set(queue.snapshot());
const walk=(d:string,rel:string):void=>{for(const e of readdirSync(d,{withFileTypes:true})){if(e.name==="target"||e.name==="node_modules"||e.name===".git")continue;const p=rel+"/"+e.name;if(e.isDirectory()){walk(join(d,e.name),p);continue}
 if(!/\.(rs|toml|json)$/.test(e.name))continue;const f=join(d,e.name);const sha=createHash("sha256").update(readFileSync(f)).digest("hex");const s=statSync(f);
 const id=book.find(p.slice(1));if(id===undefined||!manifest.live(id)||manifest.operationAt(id)!=="put"){continue}const m=manifest.shaAt(id);if(m===sha)continue;
 const hms=Number(manifest.hlcAt(id).split("-")[0]);console.log(JSON.stringify({p:p.slice(1),mtime:new Date(s.mtimeMs).toISOString().slice(5,19),store:new Date(hms).toISOString().slice(5,19),which:s.mtimeMs>hms?"local-newer":"store-newer",queued:q.has(id),origin:manifest.hlcAt(id).split("-").pop()}))}};
console.log("loaded",queue.snapshot().length);const t=process.argv[3];if(t){const id=book.find(t);console.log("probe",t,id,id!==undefined&&manifest.live(id),id!==undefined&&manifest.operationAt(id),id!==undefined&&manifest.hlcAt(id),q.has(id!))}
walk(join("C:/semio",prefix),prefix);
