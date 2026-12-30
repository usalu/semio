import fs from "node:fs";
import path from "node:path";
import cp from "node:child_process";
import {fileURLToPath} from "node:url";
const ticket=path.dirname(fileURLToPath(import.meta.url));
const arc=fs.readFileSync("🧰️framework/🔨️modules/🌱️value/♻️retirement/🔗️arc-custody/🦀️.rs","utf8");
const retirement=fs.readFileSync("🧰️framework/🔨️modules/🌱️value/♻️retirement/🦀️.rs","utf8");
const contract=fs.readFileSync("🧰️framework/🔨️modules/🌱️value/♻️retirement/🧬️contract/🦀️.rs","utf8");
const physical=fs.readFileSync("🧰️framework/🔨️modules/🌱️value/♻️retirement/🧬️contract/🔗️arc-custody/🦀️.rs","utf8");
function extract(source,key){let a=source.indexOf(key);if(a<0||source.indexOf(key,a+1)>=0)throw Error("missing or ambiguous: "+key);let open=source.indexOf("{",a),depth=0;for(let i=open;i<source.length;i++){if(source[i]==="{")depth++;else if(source[i]==="}"&&--depth===0)return source.slice(a,i+1)}throw Error("unclosed "+key)}
const leaseDeclaration="pub struct ArcLease<T:RetireOwned+Sync>(pub Option<Arc<T>>);";if(arc.split(leaseDeclaration).length!==2)throw Error("ArcLease declaration changed");
const cold=extract(arc,"impl<T:RetireOwned+Sync> RetireOwned for ArcLease<T>");
const hookAnchor="let Some(quote)=self.retirement_cold_bytes()else{return Err(self)};";if(cold.split(hookAnchor).length!==2)throw Error("cold interleaving anchor changed");
const instrumentedCold=cold.replace(hookAnchor,hookAnchor+"cold_interleave();");
const actual=["#[derive(Clone,Debug,PartialEq)] "+leaseDeclaration,extract(arc,"impl<T:RetireOwned+Sync> ArcLease<T>"),instrumentedCold,extract(physical,"pub fn shared_retirement_allocation_bytes<T>()"),extract(contract,"pub fn record_retirement_work("),extract(retirement,"pub fn retirement_cursor_birth_demand<T:RetireOwned>("),extract(retirement,"pub fn admit_retirement_cursor<T:RetireOwned>("),extract(arc,"pub struct ArcLeaseRetirement<T:RetireOwned+Sync>"),extract(arc,"impl<T:RetireOwned+Sync> ArcLeaseRetirement<T>"),extract(arc,"impl<T:RetireOwned+Sync> RetirementCursor for ArcLeaseRetirement<T>")].join("\n");
const template=fs.readFileSync(path.join(ticket,"paint-arc-retirement-stubs.rs"),"utf8");if(template.split("// @EXTRACT@").length!==2)throw Error("template anchor changed");
const out=path.join(ticket,"🗑️generated","paint-arc-exact");fs.mkdirSync(out,{recursive:true});try{const source=path.join(out,"main.rs"),bin=path.join(out,"witness");fs.writeFileSync(source,template.replace("// @EXTRACT@",actual));let result=cp.spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition","2021","--test",source,"-o",bin],{encoding:"utf8"});process.stdout.write(result.stdout);process.stderr.write(result.stderr);if(result.status!==0)process.exit(result.status??1);result=cp.spawnSync(bin,["--test-threads=1"],{encoding:"utf8"});process.stdout.write(result.stdout);process.stderr.write(result.stderr);process.exitCode=result.status??1;}finally{fs.rmSync(out,{recursive:true,force:true})}
