/** 🔬️ Builds serde_derive and semio_framework_async_macros in two root directories (each with its own cargo home, as two checkouts have), twice each, with the parallel and the serial front end, and prints the SVH and sha256 of every dylib. Run only in a build pause: `repo capacity run --memory=4096 --cpu=4 -- bun proc-macro-double-build.ts` (`--prepare` creates the roots and resolves them without compiling).
 * @see ./proc-macro-identity-2026-12-23.md */
import {execFileSync} from "node:child_process";
import {createHash} from "node:crypto";
import {cpSync,mkdirSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";

const repo=resolve(import.meta.dirname,"../../../../../../.."),base=join(tmpdir(),"semio-double-build"),prepare=process.argv.includes("--prepare");
const macros="🧰️framework/🔨️modules/⏳️async/✨️macros/📦️packages/🦀️rust",crates=["serde_derive","semio_framework_async_macros"];
const manifest=readFileSync(join(repo,"Cargo.toml"),"utf8"),profiles=manifest.split(/^(?=\[)/mu).filter(section=>section.startsWith("[profile.")).join("");
const version=/name = "serde_derive"\nversion = "([^"]+)"/u.exec(readFileSync(join(repo,"Cargo.lock"),"utf8"))![1]!;
const registry=join(repo,".cache/b/r/m/cargo/home/registry"),needed=/^(proc-macro2|quote|syn|unicode-ident|serde_derive)-\d/u;
const environment={...process.env,RUSTC_WRAPPER:"",CARGO_BUILD_RUSTC_WRAPPER:"",SEMIO_UNIT_CACHE:"off",RUST_MIN_STACK:"67108864",CARGO_ENCODED_RUSTFLAGS:undefined,RUSTFLAGS:undefined,CARGO_TARGET_DIR:undefined,CARGO_BUILD_BUILD_DIR:undefined};

function root(name:string,threads:number):string{
 const at=join(base,name);rmSync(at,{recursive:true,force:true});
 mkdirSync(join(at,"probe"),{recursive:true});mkdirSync(join(at,"macros"));mkdirSync(join(at,".cargo"));
 cpSync(join(repo,"Cargo.lock"),join(at,"Cargo.lock"));cpSync(join(repo,"rust-toolchain.toml"),join(at,"rust-toolchain.toml"));cpSync(join(repo,macros,"🦀️.rs"),join(at,"macros","🦀️.rs"));
 writeFileSync(join(at,"Cargo.toml"),`[workspace]\nresolver = "2"\nmembers = ["probe", "macros"]\n\n${profiles}`);
 writeFileSync(join(at,".cargo","config.toml"),`[build]\nrustflags = ["-Z", "threads=${threads}"]\n\n[unstable]\nembed-metadata = "DoNotEmbed"\nbuild-dir-new-layout = true\nchecksum-freshness = true\n`);
 writeFileSync(join(at,"probe","Cargo.toml"),`[package]\nname = "double-build-probe"\nversion = "0.0.0"\nedition = "2021"\n\n[lib]\npath = "lib.rs"\n\n[dependencies]\nserde_derive = "=${version}"\nsemio-framework-async-macros = { path = "../macros" }\n`);
 writeFileSync(join(at,"probe","lib.rs"),"");
 const source=readFileSync(join(repo,macros,"Cargo.toml"),"utf8");
 writeFileSync(join(at,"macros","Cargo.toml"),`[package]\nname = "semio-framework-async-macros"\nversion = "0.1.0"\nedition = "2021"\n\n${source.slice(source.indexOf("[lib]"))}`);
 const index=readdirSync(join(registry,"index"))[0]!;
 cpSync(join(registry,"index",index),join(at,"cargo-home","registry","index",index),{recursive:true});
 for(const crate of readdirSync(join(registry,"cache",index)).filter(file=>needed.test(file)))cpSync(join(registry,"cache",index,crate),join(at,"cargo-home","registry","cache",index,crate));
 return at;
}

const files=(at:string):string[]=>readdirSync(at,{recursive:true}).map(file=>join(at,String(file)));
const rows:{run:string;crate:string;sha256:string;svh:string}[]=[];
for(const [run,name,threads] of [["a-parallel","a",0],["a-parallel-again","a",0],["b-parallel","second-root",0],["a-serial","a",1],["a-serial-again","a",1],["b-serial","second-root",1]] as const){
 const at=root(name,threads),options={cwd:at,env:{...environment,CARGO_HOME:join(at,"cargo-home")},encoding:"utf8"} as const;
 if(prepare){execFileSync("cargo",["metadata","--offline","--format-version=1"],{...options,maxBuffer:1<<28,stdio:["ignore","pipe","inherit"]});console.log(run,at,"resolved");continue;}
 console.log(run,at);
 execFileSync("cargo",["build","--offline","--target-dir",join(at,"target")],{...options,stdio:"inherit"});
 for(const crate of crates){
  const dylib=files(join(at,"target")).find(file=>new RegExp(`(lib)?${crate}-[0-9a-f]+\\.(dylib|so|dll)$`,"u").test(file))!;
  const svh=/^hash (\S+)/mu.exec(execFileSync("rustc",["-Zls=root",dylib],options))![1]!;
  rows.push({run,crate,sha256:createHash("sha256").update(readFileSync(dylib)).digest("hex").slice(0,16),svh});
 }
}
if(!prepare){console.table(rows);const out=join(import.meta.dirname,"🗑️generated");mkdirSync(out,{recursive:true});writeFileSync(join(out,"twinJ-double-build.json"),JSON.stringify(rows,null,1)+"\n");}
