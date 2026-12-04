import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,writeFileSync,existsSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {closedWorkspaceV1,closureV1,materializeClosedWorkspaceV1,runClosedCargoV1} from "../🟦️.ts";

const W=(p:string,s:string)=>{mkdirSync(join(p,".."),{recursive:true});writeFileSync(p,s);};
const pkg=(n:string,deps="")=>`[package]\nname="${n}"\nversion.workspace=true\nedition.workspace=true\n[dependencies]\n${deps}\n`;
const rootText=`[workspace]
resolver = "2"
members = ["fem","fem-core","shared/util","docx","store"]
[workspace.package]
version = "0.1.0"
edition = "2021"
[workspace.dependencies]
util = { path = "shared/util" }
ghost = { path = "does/not/exist" }
`;
const make=()=>{
 const repo=mkdtempSync(join(tmpdir(),"closure-"));
 W(join(repo,"Cargo.toml"),rootText);
 for(const [d,n,deps] of [["fem","fem",'fem-core={path="../fem-core"}\n'],["fem-core","fem-core",'util={workspace=true}\n'],["shared/util","util",""],["docx","docx",'missing={path="../nope"}\n'],["store","store","this is = not [toml\n"]])W(join(repo,d,"Cargo.toml"),pkg(n,deps)),W(join(repo,d,"src/lib.rs"),"pub fn f()->u8{1}\n");
 return repo;
};
const load=(repo:string)=>(d:string)=>{const p=join(repo,d,"Cargo.toml");try{return existsSync(p)?Bun.TOML.parse(readFileSync(p,"utf8")) as any:undefined;}catch{return undefined;}};
const tc=join(process.env.HOME??"",".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin");
const env=Object.fromEntries(Object.entries({...process.env,PATH:`${tc}:${process.env.PATH}`}).filter(([k])=>!/^(RUSTC|RUSTUP|CARGO)/.test(k)));
const cargo=(argv:readonly string[],cwd:string)=>spawnSync(join(tc,"cargo"),argv.slice(1),{cwd,env:{...env,CARGO_TARGET_DIR:join(cwd,"..","t"),CARGO_BUILD_RUSTC:join(tc,"rustc"),CARGO_BUILD_RUSTC_WRAPPER:""},encoding:"utf8"});

test("closure equals the Python oracle and never loads unrelated members",()=>{
 const repo=make(),root=Bun.TOML.parse(rootText) as any;
 const seen:string[]=[],l=load(repo),c=closureV1("fem",d=>(seen.push(d),l(d)),root);
 expect(c.members).toEqual(["fem","fem-core","shared/util"]);
 expect(c.missing).toEqual([]);
 expect(seen.sort()).toEqual(["fem","fem-core","shared/util"]);
 const r=spawnSync("uv",["run","--no-project","--python","3.12","python","-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify({root:rootText,repo,root_dir:"fem"}),encoding:"utf8"});
 expect(r.status,r.stderr).toBe(0);
 expect(JSON.parse(r.stdout)).toEqual({members:c.members,missing:c.missing});
});

test("a broken path dependency of the root is reported, not hidden",()=>{
 const repo=make(),c=closureV1("docx",load(repo),Bun.TOML.parse(rootText) as any);
 expect(c.missing).toEqual(["nope"]);
});

test("an incomplete unrelated member blocks the workspace build but not the closed build, with a receipt from the same invocation",()=>{
 const probe=spawnSync(join(tc,"cargo"),["--version"],{env,encoding:"utf8"});
 if(probe.status!==0)return;
 const repo=make(),root=Bun.TOML.parse(rootText) as any;
 const blocked=cargo(["cargo","tree","-p","fem","--offline"],repo);
 expect(blocked.status).not.toBe(0);
 expect(blocked.stderr).toMatch(/nope|docx|store/);
 const c=closureV1("fem",load(repo),root),w=closedWorkspaceV1(rootText,c,repo);
 const gen=join(repo,"..",`gen-${Date.now()}`),mp=materializeClosedWorkspaceV1(w,gen);
 const calls:string[][]=[];
 const receipt=runClosedCargoV1(w,mp,"tree","fem",["--offline"],argv=>{calls.push([...argv]);const r=cargo(argv,gen);expect(r.status,r.stderr).toBe(0);return r;});
 expect(receipt.status).toBe(0);
 expect(calls).toEqual([[...receipt.argv]]);
 expect(receipt.members).toEqual(c.members);
 expect(receipt.manifestDigest).toBe(w.manifestDigest);
 expect(w.manifest).not.toContain("docx");
});
