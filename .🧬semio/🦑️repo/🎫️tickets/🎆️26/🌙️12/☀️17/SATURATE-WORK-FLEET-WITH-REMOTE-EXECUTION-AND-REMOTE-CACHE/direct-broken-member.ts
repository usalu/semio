import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {homedir} from "node:os";
import {closeDirectCargoV1,loadableSelectionV1,lockCurrentForLoadableV1,tolerantMembersV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️cargo-closure/🧰️direct/🟦️.ts";
const bin=join(homedir(),".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"),env={PATH:bin+":"+process.env.PATH!,HOME:"/tmp",CARGO_HOME:join(homedir(),".cargo"),RUSTC:join(bin,"rustc"),CARGO_NET_OFFLINE:"true"};
const root=realpathSync(mkdtempSync("/tmp/direct-evidence-")),c=(n:string,b="")=>`[package]\nname="${n}"\nversion="0.1.0"\nedition="2021"\n${b}\n`;
for(const [p,t] of Object.entries({"Cargo.toml":`[workspace]\nresolver="2"\nmembers=["crates/*"]\n`,"crates/a/Cargo.toml":c("a",`[dependencies]\nb={path="../b"}\n`),"crates/a/src/lib.rs":"","crates/b/Cargo.toml":c("b"),"crates/b/src/lib.rs":"","crates/bad/Cargo.toml":"[package\nname="})){mkdirSync(dirname(join(root,p)),{recursive:true});writeFileSync(join(root,p),t);}
const run=(args:string[])=>spawnSync(join(bin,"cargo"),args,{cwd:root,env,encoding:"utf8"});
rmSync(join(root,"crates/bad"),{recursive:true});const gen=run(["generate-lockfile","--offline"]);mkdirSync(join(root,"crates/bad"));writeFileSync(join(root,"crates/bad/Cargo.toml"),"[package\nname=");
console.log("generate-lockfile",gen.status);
console.log("whole check --workspace:",run(["check","--workspace","--offline"]).status,run(["check","--workspace","--offline"]).stderr.split("\n")[0]);
const m=tolerantMembersV1(root)!;console.log("members",JSON.stringify(m));
const sel=loadableSelectionV1(["check","--workspace","--offline"],m);console.log("selection",sel.join(" "));
const d=closeDirectCargoV1({root,cwd:root,args:sel,environment:env,directory:root+"-gen"});console.log("closed",d.closed,d.notice);
console.log("closed check status",run([...d.args]).status);
console.log("lock current",JSON.stringify(lockCurrentForLoadableV1({root,workspace:root,environment:env,directory:root+"-gen"})));
rmSync(root,{recursive:true,force:true});rmSync(root+"-gen",{recursive:true,force:true});
