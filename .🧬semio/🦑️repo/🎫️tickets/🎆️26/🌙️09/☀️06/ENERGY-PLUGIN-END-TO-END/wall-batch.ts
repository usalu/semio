/** 🧰️ Mounts the schema, native geometry and exchange wall basis as one verified source batch. */
import { existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, statSync, writeFileSync, linkSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
import { buildWallModelOverlay } from "./wall-model-stage.ts";

type Entry = { path: string; before: string | null; after: string };
const root = process.cwd();
const ticket = import.meta.dir;
const sha = (bytes: Uint8Array | string) => new Bun.CryptoHasher("sha256").update(bytes).digest("hex");
const python = `
import json,sys,runpy
engine_path,codec_path=sys.argv[1:3]
sys.argv=[engine_path]
e=runpy.run_path(engine_path)
sys.argv=[codec_path]
c=runpy.run_path(codec_path)
out=[]
for path,after in e["output"].items():
 out.append({"path":str(path),"before":e["expected"][str(path.relative_to(e["base"]))],"after":after})
for path,after in c["staged"].items():
 out.append({"path":path,"before":c["hashes"][c["paths"].index(path)],"after":after})
print(json.dumps(out,ensure_ascii=False))
`;
const cmd=Bun.spawn(["repo","tools","exec","--light","python3","--","-c",python,join(ticket,"wall-kernel-stage.py"),join(ticket,"wall-exchange-stage.py")],
  {stdout:"pipe",stderr:"pipe"});
const output=await new Response(cmd.stdout).text();
if(await cmd.exited)throw Error(output+"\n"+await new Response(cmd.stderr).text());
const lines=output.trim().split("\n");
const staged: Entry[] = JSON.parse(lines.findLast(line=>line.startsWith("[{")) ?? "null");
if(!Array.isArray(staged)||staged.length!==11)throw Error("The coordinated engine and exchange plans are incomplete");
const schema: Entry[]=[...buildWallModelOverlay()].map(([path,value])=>({path,before:sha(value.before),after:value.after}));
const entries=[...staged,...schema].map(row=>({...row,path:relative(root,resolve(root,row.path))}));
if(entries.length!==25||new Set(entries.map(row=>row.path)).size!==entries.length)throw Error("The coordinated wall plan has overlapping or missing paths");

const all=entries.map(row=>{
  const path=resolve(root,row.path);
  if(!path.startsWith(root+sep)||path.length>256)throw Error("Unsupported worktree source path: "+row.path);
  const bytes=existsSync(path)?readFileSync(path):null;
  if(bytes&&lstatSync(path).isSymbolicLink())throw Error("Unexpected source symlink: "+row.path);
  if((bytes?sha(bytes):null)!==row.before)throw Error("The tracked preimage changed: "+row.path);
  return {...row,path,bytes,hash:sha(row.after)};
});
const apply=process.argv.includes("--apply");
if(apply){
  const generated=join(ticket,"🗑️generated");
  mkdirSync(generated,{recursive:true});
  const working=mkdtempSync(join(generated,"wall-landing-"));
  const installed: typeof all = [];
  try {
    const prepared=all.map((row,index)=>{
      mkdirSync(dirname(row.path),{recursive:true});
      if(statSync(dirname(row.path)).dev!==statSync(working).dev)throw Error("Target differs from staging device: "+row.path);
      const replace=join(working,"next-"+index), previous=join(working,"base-"+index);
      const mode=row.before===null?0o644:statSync(row.path).mode&0o777;
      writeFileSync(replace,row.after,{flag:"wx",mode});
      if(row.bytes)writeFileSync(previous,row.bytes,{flag:"wx",mode});
      return {...row,replace,previous};
    }).sort((a,b)=>Number(a.before!==null)-Number(b.before!==null));
    for(const row of prepared){
      const live=existsSync(row.path)?sha(readFileSync(row.path)):null;
      if(live!==row.before)throw Error("The tracked preimage changed before mount: "+row.path);
    }
    try {
      for(const row of prepared){
        if(row.before===null)linkSync(row.replace,row.path);
        else renameSync(row.replace,row.path);
        installed.push(row);
      }
      for(const row of installed)if(sha(readFileSync(row.path))!==row.hash)throw Error("Live bytes changed after mount: "+row.path);
    } catch (error) {
      for(const row of prepared.slice().reverse()){
        if(!installed.includes(row)||!existsSync(row.path)||sha(readFileSync(row.path))!==row.hash)continue;
        if(row.before===null)rmSync(row.path);else renameSync(row.previous,row.path);
      }
      throw error;
    }
  } finally { rmSync(working,{recursive:true,force:true}); }
}
console.log(JSON.stringify({mounted:apply,files:all.length,changed:all.map(row=>({path:relative(root,row.path),before:row.before,after:row.hash}))}));
