import {createHash} from "node:crypto";
import {mkdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";

const [facet,out]=process.argv.slice(2),module_="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree",sha=data=>createHash("sha256").update(data).digest("hex");
const body=readFileSync(new URL(`./probe-${facet}.body.mjs`,import.meta.url),"utf8");
const installer=`import {existsSync,readdirSync,readFileSync,statSync,lstatSync,realpathSync} from "node:fs";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
const home=process.env.HOME,entry=process.env.SEMIO_FLEET_ENTRY_DIR??join(home,"Library","Application Support","semio","fleet","entry");
const manifest=JSON.parse(readFileSync(join(entry,"entry.json"),"utf8")),wt=manifest.worktree;
const sh=(c,a)=>{const r=spawnSync(c,a,{encoding:"utf8",timeout:20000});return (r.stdout??"")+(r.stderr??"");};
let facts;try{facts=await (async()=>{${body}})();}catch(e){facts="ERR "+String(e.message).slice(0,150);}
process.stdout.write(JSON.stringify({action:"current",f:facts})+"\\n");
process.exit(0);
`;
const rows=[{path:join(module_,"🔁️replica","🥾️entry","🟨️.mjs"),text:installer}];
const files=rows.map(row=>({bytes:Buffer.byteLength(row.text),executable:false,path:row.path,sha256:sha(Buffer.from(row.text))})).sort((a,b)=>a.path<b.path?-1:1);
const digest=sha(Buffer.from(JSON.stringify(files))),dir=join(out,digest);
rmSync(dir,{recursive:true,force:true});
for(const row of rows){const file=join(dir,"files",row.path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,row.text);}
writeFileSync(join(dir,"sealed.json"),JSON.stringify({createdMs:Date.now(),digest,files}));
process.stdout.write(`${JSON.stringify({digest,dir,files:files.length})}\n`);
