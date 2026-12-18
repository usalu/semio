/** 🌱️ Contract: a generated Rust host seeded from the lock of its workspace keeps a pinned yanked registry version that a fresh offline resolution cannot select, and the refresh only prunes what the host does not use.
 * @see ../../🖥️host/🏗️materialization/🟦️.ts */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{createHash}from"node:crypto";
import{mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{cargoLockPathOnlyV1}from"../../../../../../🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🟦️.ts";
import{seedRustHostLockV1}from"../../🖥️host/🏗️materialization/🟦️.ts";
import fixture from"../🧫️fixtures/🌱️rust-host-lock-seed/🔣️.json"with{type:"json"};

const{registry,host,workspaceLock}=fixture;

test("a host lock seeded from its workspace keeps a pinned yanked version and prunes unused entries offline",()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-host-seed-"));
 try{
  const stage=join(root,"stage",`${registry.crate}-${registry.version}`),local=join(root,"registry"),home=join(root,"home"),dir=join(root,"host"),workspace=join(root,"repo","ws");
  mkdirSync(join(stage,"src"),{recursive:true});mkdirSync(join(local,registry.index,".."),{recursive:true});mkdirSync(home,{recursive:true});mkdirSync(dir,{recursive:true});mkdirSync(join(workspace,"crate"),{recursive:true});
  writeFileSync(join(stage,"Cargo.toml"),`[package]\nname = "${registry.crate}"\nversion = "${registry.version}"\nedition = "2021"\n`);writeFileSync(join(stage,"src","lib.rs"),"");
  const archive=join(local,`${registry.crate}-${registry.version}.crate`),packed=spawnSync("tar",["-czf",archive,"-C",join(root,"stage"),`${registry.crate}-${registry.version}`],{encoding:"utf8",env:{...process.env,COPYFILE_DISABLE:"1"}});expect(packed.status,packed.stderr).toBe(0);
  const checksum=createHash("sha256").update(readFileSync(archive)).digest("hex");
  writeFileSync(join(local,registry.index),JSON.stringify({name:registry.crate,vers:registry.version,deps:[],cksum:checksum,features:{},yanked:registry.yanked,links:null})+"\n");
  writeFileSync(join(home,"config.toml"),`[source.crates-io]\nreplace-with = "local"\n\n[source.local]\nlocal-registry = ${JSON.stringify(local)}\n`);
  const source="registry+https://github.com/rust-lang/crates.io-index",entry=(name:string,sum:string)=>`[[package]]\nname = "${name}"\nversion = "${registry.version}"\nsource = "${source}"\nchecksum = "${sum}"\n\n`;
  const seed=`version = 4\n\n${entry(workspaceLock.pinned,checksum)}${entry(workspaceLock.unused,"0".repeat(64))}`;
  writeFileSync(join(workspace,"Cargo.lock"),seed);writeFileSync(join(root,"repo","Cargo.lock"),"version = 4\n");
  const manifest=`[workspace]\n\n[package]\nname = "${host.name}"\nversion = "0.0.0"\nedition = "2021"\n\n[lib]\npath = "lib.rs"\n\n[dependencies]\n${registry.crate} = "${host.requirement}"\n`;
  writeFileSync(join(dir,"lib.rs"),"");writeFileSync(join(dir,"Cargo.toml"),manifest);
  const cargo=(...args:string[])=>spawnSync("cargo",[...args,"--offline","--manifest-path",join(dir,"Cargo.toml")],{encoding:"utf8",cwd:root,env:{...process.env,CARGO_HOME:home,CARGO_NET_OFFLINE:"true",RUSTC_WRAPPER:"",CARGO_BUILD_RUSTC_WRAPPER:""}});
  const fresh=cargo("generate-lockfile");expect(fresh.status,fresh.stderr).not.toBe(0);expect(fresh.stderr).toContain("yanked");rmSync(join(dir,"Cargo.lock"),{force:true});
  expect(seedRustHostLockV1(root,dir,"changed manifest",["repo/ws/crate"])).toBe(true);
  expect(readFileSync(join(dir,"Cargo.lock"),"utf8")).toBe(seed);
  const refreshed=cargo("metadata","--format-version=1");expect(refreshed.status,refreshed.stderr).toBe(0);
  const after=readFileSync(join(dir,"Cargo.lock"),"utf8");
  expect(after).toContain(`name = "${workspaceLock.pinned}"`);expect(after).not.toContain(workspaceLock.unused);
  expect(cargoLockPathOnlyV1(seed,after)).toBe(true);
  expect(seedRustHostLockV1(root,dir,manifest,["repo/ws/crate"])).toBe(false);
  expect(readFileSync(join(dir,"Cargo.lock"),"utf8")).toBe(after);
 }finally{rmSync(root,{recursive:true,force:true});}
});
