import assert from "node:assert/strict";
import {resolve,join} from "node:path";
const g=join(import.meta.dir,"🗑️generated"),deps=join(g,"aligned-release-deps"),host=".cache/b/r/m/u/l/p35e9b/release/build/serde_json/e34a21a7877bd2b9/out/libserde_json-e34a21a7877bd2b9.rmeta";
const rustc="/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc";
const base="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity";
const out=join(g,"libcapacity_decision_notice.rlib");
function run(args:string[],stdin?:string){const r=Bun.spawnSync([rustc,...args],{stdin:stdin?Buffer.from(stdin):undefined,stdout:"pipe",stderr:"pipe"});if(r.exitCode!==0)throw Error(r.stderr.toString());}
run(["--edition=2021","--crate-type=rlib","--crate-name","semio_framework_capacity_decision","-L","dependency="+deps,"--extern","serde_json="+resolve(host),"-o",out,resolve(base+"/📏️decision/🦀️.rs")]);
let code='extern crate self as semio_framework_capacity_ledger;\nextern crate self as semio_framework_capacity_sampling;\npub type Value=serde_json::Value;\npub struct Roster { pub grants:Vec<Value>, pub waiters:Vec<Value> }\npub static SCHEMA:std::sync::LazyLock<Value>=std::sync::LazyLock::new(||serde_json::from_str(include_str!('+JSON.stringify(resolve(base+"/🧬️schema/🔣️.json"))+')).unwrap());\nstruct Plan(Value);impl Plan {fn document(&self)->&Value{&self.0}}\nstruct GatePolicy{plan:Plan}\nstruct Pending<\'a>{waiter:&\'a Value,arrived_at:u64}\n#[path='+JSON.stringify(resolve(base+"/🎫️gate/🚪️selection/notice.rs"))+'] mod notice;\n';
if(process.env.CAPACITY_REFRESH_CORPUS==="1") {
 let notice=await Bun.file(base+"/🎫️gate/🚪️selection/notice.rs").text();
 const corpus=await Bun.file(base+"/🧪️tests/🧾️blockers/🧫️fixtures/wait-lines.json").json();
 const schema=await Bun.file(base+"/🧬️schema/🔣️.json").json();
 for(const row of corpus.rows) if(row.reason==="load") for(const key of ["waiting","again"]) { row.lines.en[key]=row.lines.en[key].replace("the cores are fully booked by our own running jobs",schema.definitions.Messages.const.en.reasons.load);row.lines.de[key]=row.lines.de[key].replace("die Kerne sind von unseren laufenden Jobs voll belegt",schema.definitions.Messages.const.de.reasons.load); }
 const needle='include_str!("../../🧪️tests/🧾️blockers/🧫️fixtures/wait-lines.json")';
 if(notice.split(needle).length!==2)throw Error("corpus anchor");notice=notice.replace(needle,JSON.stringify(JSON.stringify(corpus)));
 notice=notice.replace(/^\/\/!.*$/gm,"").replace(/include_str!\("(\.\.\/[^"]+)"\)/g,(_,p)=>"include_str!("+JSON.stringify(resolve(base+"/🎫️gate/🚪️selection/",p))+")");
 code=code.replace("#[path="+JSON.stringify(resolve(base+"/🎫️gate/🚪️selection/notice.rs"))+"] mod notice;","mod notice {\n"+notice+"\n}");
}
run(["--edition=2021","--test","-Adead_code","-L","dependency="+deps,"--extern","serde_json="+resolve(host),"--extern","semio_framework_capacity_decision="+out,"-o",join(g,"capacity-notice-test"),"-"],code);
const t=Bun.spawnSync([join(g,"capacity-notice-test"),"--nocapture",...process.argv.slice(2)],{stdout:"pipe",stderr:"pipe"});process.stdout.write(t.stdout);process.stderr.write(t.stderr);assert.equal(t.exitCode,0,"actual notice tests");
