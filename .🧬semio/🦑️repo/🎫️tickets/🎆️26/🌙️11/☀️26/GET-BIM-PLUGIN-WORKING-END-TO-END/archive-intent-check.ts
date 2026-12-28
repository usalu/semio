import {readFileSync,mkdirSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {Database} from "bun:sqlite";
const root=process.cwd(),plugin=join(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"),owner=join(plugin,"🗃️document/🗄️document-archive-load"),source=readFileSync(join(owner,"🦀️.rs"),"utf8");
const rows=JSON.parse(readFileSync(join(owner,"🧪️tests/🔀️intent/🔣️.json"),"utf8"));
const db=new Database(":memory:");try{for(const row of rows){const oracle=db.query("select ?1 = case when ?2 then 'Merge' else 'Restore' end as matches").get(row.intent,Number(row.merge)) as {matches:number};if(Boolean(oracle.matches)!==row.matches)throw Error("SQLite intent mismatch");}}finally{db.close();}
const segment=source.match(/#\[derive\(Clone, Copy, Debug, PartialEq, Eq\)\]\s*pub enum ArchiveLoadIntent\s*\{[^}]+\}\s*impl ArchiveLoadIntent\s*\{[\s\S]*?\n\}/u)?.[0];if(!segment)throw Error("Archive intent definition and mapping missing");
const paths=["🧵️instance/📄️docs/🦠️envelope/📥️staging/🦠️envelope-jobs/🦀️.rs","🧵️instance/📄️docs/🦠️envelope/📥️staging/⏪️time-travel/🦀️.rs","🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs","🧵️instance/🔌️plugin-app-impl/🦀️.rs","🪜️maintenance-ladder/🦀️.rs"];
for(const p of paths)if(/\b(?:entry|load|active)\.merge\b/u.test(readFileSync(join(plugin,p),"utf8")))throw Error("stale merge field: "+p);
const target=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/🗑️generated/archive-intent"),src=join(target,"src");mkdirSync(src,{recursive:true});
writeFileSync(join(target,"Cargo.toml"),'[package]\nname="archive-intent-fixture"\nversion="0.1.0"\nedition="2021"\n[workspace]\n');
const assertions=rows.map((row:{intent:string;merge:boolean;matches:boolean})=>`assert_eq!(ArchiveLoadIntent::${row.intent} == ArchiveLoadIntent::from_merge(${row.merge}), ${row.matches});`).join("\n");
writeFileSync(join(src,"lib.rs"),segment+"\n#[test] fn fixture() {\n"+assertions+"\n}\n");
const result=Bun.spawnSync(["repo","tools","exec","--light","cargo","--","test","--manifest-path",join(target,"Cargo.toml"),"--offline"],{cwd:root,env:{...process.env,CARGO_TARGET_DIR:join(target,"target")},stdout:"pipe",stderr:"pipe"});process.stdout.write(result.stdout);process.stderr.write(result.stderr);if(result.exitCode!==0)process.exit(result.exitCode??1);console.log("SQLite and actual Rust intent definition agree on all fixture rows");
