import {createHash} from "node:crypto";
import {chmod,lstat,mkdir,readFile,writeFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import {load,STORE} from "./wipe-recovery-load.ts";
import {blobPathV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts";
const ROOT="/Users/ueli/Documents/semio",OUT=`${ROOT}/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated/recovery`;
if(ROOT.length<10||OUT.length<ROOT.length)throw Error("paths");
const plan=JSON.parse(await readFile(`${OUT}/plan.json`,"utf8")) as {dStart:string;dEnd:string;rows:{path:string;cls:string;pre:{hlc:string;sha256:string;executable?:boolean;bytes:number};cur?:string}[]};
const todo=plan.rows.filter(r=>r.cls.startsWith("restore-"));
const {events}=await load();
const log:string[]=[];
for(const r of todo){
 const abs=join(ROOT,r.path);
 if(!abs.startsWith(ROOT+"/")||r.path===""||r.path.startsWith("/")||r.path.includes(".."))throw Error("bad path "+r.path);
 const newer=events.filter(e=>e.path===r.path&&e.hlc>r.pre.hlc);
 const rest=newer.filter(e=>!(e.o==="g1-m06"&&(e.operation==="put"||(e.operation==="delete"&&e.hlc>=plan.dStart&&e.hlc<=plan.dEnd))));
 if(rest.length){log.push(`SKIP newer event ${r.path} ${rest.map(e=>e.hlc).join()}`);continue;}
 const st=await lstat(abs).catch(()=>undefined);
 if(st&&!st.isFile()){log.push(`SKIP not file ${r.path}`);continue;}
 if(st){const now=createHash("sha256").update(await readFile(abs)).digest("hex");if(now!==r.cur){log.push(`SKIP changed since plan ${r.path}`);continue;}}
 const bytes=await readFile(blobPathV1(STORE,r.pre.sha256));
 if(createHash("sha256").update(bytes).digest("hex")!==r.pre.sha256||bytes.length!==r.pre.bytes){log.push(`SKIP blob corrupt ${r.path}`);continue;}
 await mkdir(dirname(abs),{recursive:true});
 await writeFile(abs,bytes);
 await chmod(abs,r.pre.executable?0o755:0o644);
 log.push(`WROTE ${r.cls} ${r.path} ${r.pre.sha256}`);
}
await writeFile(`${OUT}/apply-log2.txt`,log.join("\n")+"\n");
console.log(log.join("\n"));
