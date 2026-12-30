/** 🔢️ Checksum of the installed gate files of a stage laid over live, as `🔢️gate-text.test.ts` computes it. Reads files only. Usage: gate-text-sha.ts <stage folder> <version> */
import {createHash} from "node:crypto";import {existsSync,readFileSync} from "node:fs";import {join} from "node:path";
const [stage,version]=process.argv.slice(2),root="/Users/ueli/Documents/semio",M="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh";
const at=(path:string)=>{const staged=join(stage!,"tree",path);return existsSync(staged)?staged:join(root,path);},read=(path:string)=>readFileSync(at(path),"utf8").replace(/\r\n/gu,"\n");
const {gateClosureV1}=await import(at(M+"/🧩️gate-closure/🟨️.mjs")),program=read(M+"/🟨️.mjs");
const rows=[{path:"mesh.mjs",text:program},{path:"mesh-schema.json",text:read(M+"/🧬️schema/🔣️.json")},{path:"💽️statfs/🟨️.mjs",text:read("🧰️framework/🔨️modules/🏃️process/🆓️free-space/📖️statfs-reader/🟨️.mjs")},...gateClosureV1(program,(path:string)=>read(M+"/"+path)).map((path:string)=>({path,text:read(M+"/"+path)}))].sort((left,right)=>left.path<right.path?-1:1);
if(!program.includes(`meshGateVersionV1=${version};`))throw Error("another version in the program");
console.error(rows.map(row=>row.path).join(" "));console.log(JSON.stringify({version:Number(version),sha256:createHash("sha256").update(rows.map(row=>`${row.path}\0${row.text}\0`).join("")).digest("hex")}));
