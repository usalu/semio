/** 🛫️ Pre-flight for the sourcing launch: bundles the launch entry and the playground command graph without running them, so every unresolved import or missing named export across the replicated tree is listed at once instead of one per launch. With `--fix`, each failing importer that the replica changed after the baseline cut (PREFLIGHT_CUT, else the newest) is backed up and reset to that cut's copy, until the graph resolves or nothing is left to reset. */
import {copyFileSync,existsSync,mkdirSync,readdirSync,statSync} from "node:fs";
import {dirname,join} from "node:path";
const root="/Users/ueli/Documents/semio",cuts=`${process.env.HOME}/.lv/o/3f08/c`,backup=join(dirname(import.meta.path),"🗑️generated","preflight-restore");
const entries=[`${root}/📜️script.ts`,`${root}/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🟦️.ts`,`${root}/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts`,`${root}/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️script.ts`];
const pinned=process.env.PREFLIGHT_CUT,cut=pinned?{name:pinned,at:statSync(join(cuts,pinned)).mtimeMs}:readdirSync(cuts).filter(name=>!name.startsWith(".")).map(name=>({name,at:statSync(join(cuts,name)).mtimeMs})).sort((a,b)=>b.at-a.at)[0]!;
const failures=async()=>{const result=await Bun.build({entrypoints:entries,target:"bun",throw:false,packages:"external"});return result.logs.filter(log=>log.level==="error").map(log=>({text:String(log.message).split("\n")[0],file:log.position?.file?.replace(root+"/","")??""}));};
const reset=new Set<string>();
for(;;){
 const rows=await failures();if(!rows.length){console.log(`preflight ok (cut ${cut.name}; reset ${[...reset].join(", ")||"none"})`);process.exit(0);}
 for(const row of rows)console.log(`${row.text} @ ${row.file}`);
 if(!process.argv.includes("--fix"))process.exit(1);
 const next=[...new Set(rows.map(row=>row.file))].filter(file=>file&&!reset.has(file)&&existsSync(join(cuts,cut.name,file))&&statSync(join(root,file)).mtimeMs>cut.at);
 if(!next.length){console.log("preflight: nothing left to reset");process.exit(1);}
 for(const file of next){const saved=join(backup,file);mkdirSync(dirname(saved),{recursive:true});copyFileSync(join(root,file),saved);copyFileSync(join(cuts,cut.name,file),join(root,file));reset.add(file);console.log(`reset ${file}`);}
}
