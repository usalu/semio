import {readFileSync} from "node:fs";
import {resolve} from "node:path";
const root=process.cwd(), stage=resolve(import.meta.dir,"🗑️generated/ug/tree"),paths=["🧰️framework/🔨️modules/🌱️value/✨️derive/⚙️expansion/🦀️.rs","🧰️framework/🔨️modules/🌱️value/✨️derive/🏭️factory/🧪️tests/🦀️.rs"];
for(const path of paths){const p=Bun.spawnSync(["repo","tools","exec","--light","rustup","--","run","nightly-2026-07-20","rustfmt","--edition","2021","--emit","stdout"],{cwd:root,stdin:new Blob([readFileSync(resolve(stage,path))]),stdout:"ignore",stderr:"pipe"});if(p.exitCode!==0)throw Error(path+": "+new TextDecoder().decode(p.stderr));console.log(JSON.stringify({path,parsed:true}));}
