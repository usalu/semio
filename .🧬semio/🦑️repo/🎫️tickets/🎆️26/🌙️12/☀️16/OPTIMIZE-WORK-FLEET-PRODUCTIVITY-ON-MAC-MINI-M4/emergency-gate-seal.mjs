import {createHash} from "node:crypto";
import {mkdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {pathToFileURL} from "node:url";

const [worktree,out]=process.argv.slice(2),module_="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree",mesh=join(module_,"🔁️replica","🧷️sidecars","🕸️mesh"),sha=data=>createHash("sha256").update(data).digest("hex");
const {gateClosureRowsV1}=await import(pathToFileURL(join(worktree,mesh,"🧩️gate-closure","🟨️.mjs")).href);
const program=readFileSync(join(worktree,mesh,"🟨️.mjs"),"utf8"),rows=[{path:join(mesh,"🟨️.mjs"),text:program},{path:join(mesh,"🧬️schema","🔣️.json"),text:readFileSync(join(worktree,mesh,"🧬️schema","🔣️.json"),"utf8")},...gateClosureRowsV1(join(worktree,mesh),program).map(row=>({path:join(mesh,...row.path.split("/")),text:row.text}))];
const installer=`import {existsSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
const here=dirname(fileURLToPath(import.meta.url)),entry=process.env.SEMIO_FLEET_ENTRY_DIR??join(process.env.HOME,"Library","Application Support","semio","fleet","entry");
const boot=await import(pathToFileURL(join(entry,"boot.mjs")).href),source=join(here,"..","🧷️sidecars","🕸️mesh");
const gate=boot.refreshGateV1({from:entry,entry,source});
process.stdout.write(JSON.stringify({action:"current",gate})+"\\n");
process.exit(gate.action==="refreshed"||gate.action==="current"?0:3);
`;
rows.push({path:join(module_,"🔁️replica","🥾️entry","🟨️.mjs"),text:installer});
const files=rows.map(row=>({bytes:Buffer.byteLength(row.text),executable:false,path:row.path,sha256:sha(Buffer.from(row.text))})).sort((a,b)=>a.path<b.path?-1:1);
const digest=sha(Buffer.from(JSON.stringify(files))),dir=join(out,digest);
rmSync(dir,{recursive:true,force:true});
for(const row of rows){const file=join(dir,"files",row.path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,row.text);}
writeFileSync(join(dir,"sealed.json"),JSON.stringify({createdMs:Date.now(),digest,files}));
process.stdout.write(`${JSON.stringify({digest,dir,files:files.length})}\n`);
