import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
const module=process.argv[2]!,live=process.argv[3]!,chain=process.argv[4]!;
const {preflightCargoManifestV1}=await import(module+"/🟦️.ts");
const ms=(start:number)=>((performance.now()-start)).toFixed(0)+" ms";
const crate=(name:string,extra="",src="pub fn f()->u8{1}\n")=>({[`${name}/Cargo.toml`]:`[package]\nname = "${name}"\nversion = "0.1.0"\nedition = "2021"\n${extra}`,[`${name}/src/lib.rs`]:src});
const files={"Cargo.toml":'[workspace]\nresolver = "2"\nmembers = ["hub","helper"]\n',...crate("hub",'[features]\nserver = []\n[dev-dependencies]\nhelper = { path = "../helper" }\n',"pub fn f()->u8{helper::g()}\n"),...crate("helper","","pub fn g()->u8{2}\n"),...crate("stray")};
const root=mkdtempSync(join(tmpdir(),"pf1-repro-"));
for(const [path,text] of Object.entries(files)){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);}
const selection={root,packages:["hub","stray"],features:"servr",profile:"release" as const,changed:[]};
let at=performance.now();const report=await preflightCargoManifestV1(selection);const preflight=ms(at);
console.log(`reproduction: 3 refusals planted (unlisted crate, feature typo, dev-only crate in release code)`);
console.log(`after  preflight, all refusals in one pass: ${preflight}, findings: ${report.findings.map((row:{code:string;subject:string})=>row.code+"|"+row.subject).join("; ")}`);
const env={...process.env,RUSTUP_TOOLCHAIN:chain,CARGO_TARGET_DIR:join(root,"target")};
for(const [label,args] of [["before cargo, first refusal of the unlisted crate (cargo build -p stray)",["build","--release","--offline","-p","stray"]],["before cargo, feature typo (-p hub --features servr)",["build","--release","--offline","-p","hub","--features","servr"]],["before cargo, dev-only crate used by release code (-p hub): needs a compile",["build","--release","--offline","-p","hub"]]] as const){
 at=performance.now();const run=spawnSync("cargo",args,{cwd:root,env,encoding:"utf8"});
 console.log(`${label}: ${ms(at)} to refusal, exit ${run.status}, ${(run.stderr.split("\n").find(line=>line.startsWith("error"))??"").slice(0,110)}`);
}
at=performance.now();const fixed=await preflightCargoManifestV1({root,packages:["hub"],features:"server",profile:"release",changed:[]});
console.log(`after  preflight, hub without the typo: ${ms(at)}, findings: ${fixed.findings.map(row=>row.code+"|"+row.subject).join("; ")}`);
rmSync(root,{recursive:true,force:true});
at=performance.now();const real=await preflightCargoManifestV1({root:live,packages:["semio-framework-runtime-language"],profile:"release",changed:[]});
console.log(`live checkout (${live}): scoped preflight ${ms(at)}, members ${real.checked.members}, manifests read ${real.checked.manifests}, files scanned ${real.checked.files}, refusals ${real.refusals}, findings ${real.findings.map(row=>row.code+"|"+row.subject).join("; ")||"none"}`);
at=performance.now();const metadata=spawnSync("cargo",["metadata","--no-deps","--offline","--format-version","1"],{cwd:live,env:{...process.env,RUSTUP_TOOLCHAIN:chain},encoding:"utf8",maxBuffer:1<<30});
console.log(`live checkout: cargo metadata --no-deps (the cheapest cargo answer) ${ms(at)}, exit ${metadata.status}`);
