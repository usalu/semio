/** 🧪️ Contract: a staged workspace with a member Cargo cannot load settles through the closure of the loadable members: a lock that is current for them stays as captured and is reported, a lock that needs a refresh is reported (or refuses a strict capture) naming the broken member instead of a Cargo failure.
 * @see ../🧬️schema/🔣️.json */
import{afterAll,beforeAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{existsSync,mkdirSync,readdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{dirname,join}from"node:path";
import{homedir,tmpdir}from"node:os";
import{fileURLToPath}from"node:url";
import{settleSnapshotCargoLocksV1}from"../🟦️.ts";

const toolchain=():string|undefined=>{
 const base=join(process.env.RUSTUP_HOME??join(homedir(),".rustup"),"toolchains");
 try{
  const channel=/^channel\s*=\s*"([^"]+)"/mu.exec(readFileSync(join(fileURLToPath(new URL("../../../../../../../",import.meta.url)),"rust-toolchain.toml"),"utf8"))?.[1],name=readdirSync(base).find(row=>channel!==undefined&&row.startsWith(channel))??readdirSync(base).find(row=>row.startsWith("stable"));
  return name!==undefined&&existsSync(join(base,name,"bin","cargo"))?join(base,name,"bin"):undefined;
 }catch{return undefined;}
};
const scratchRoot=process.platform==="win32"?tmpdir():"/tmp",saved={...process.env},bin=toolchain(),real=bin===undefined?test.skip:test;
beforeAll(()=>{
 if(bin===undefined)return;
 for(const name of Object.keys(process.env))if(/^(RUSTC|RUSTC_WRAPPER|RUSTC_WORKSPACE_WRAPPER|RUSTFLAGS|RUSTDOC|CARGO_.*|SEMIO_.*)$/u.test(name))delete process.env[name];
 process.env.CARGO_HOME=join(homedir(),".cargo");process.env.HOME=mkdtempSync(join(scratchRoot,"lock-home-"));process.env.PATH=bin+":"+saved.PATH;process.env.RUSTC=join(bin,"rustc");
});
afterAll(()=>{for(const name of Object.keys(process.env))delete process.env[name];Object.assign(process.env,saved);});
const crate=(name:string,body="")=>`[package]\nname="${name}"\nversion="0.1.0"\nedition="2021"\n${body}\n`;
const files={"Cargo.toml":`[workspace]\nresolver="2"\nmembers=["crates/*"]\n`,"crates/app/Cargo.toml":crate("app",`[dependencies]\nlib={path="../lib"}\n`),"crates/app/src/lib.rs":"","crates/lib/Cargo.toml":crate("lib"),"crates/lib/src/lib.rs":"","crates/bad/Cargo.toml":"[package\nname="};
const stage=(extra:Readonly<Record<string,string>>={})=>{
 const root=realpathSync(mkdtempSync(join(scratchRoot,"lock-broken-")));
 const good=realpathSync(mkdtempSync(join(scratchRoot,"lock-good-")));
 for(const [path,text] of Object.entries(files)){if(path.includes("bad"))continue;mkdirSync(dirname(join(good,path)),{recursive:true});writeFileSync(join(good,path),text);}
 const made=spawnSync("cargo",["generate-lockfile","--offline"],{cwd:good,encoding:"utf8"});
 if(made.status!==0)throw Error(made.stderr);
 for(const [path,text] of Object.entries({...files,"Cargo.lock":readFileSync(join(good,"Cargo.lock"),"utf8"),...extra})){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);}
 rmSync(good,{recursive:true,force:true});
 return {root,files:Object.keys({...files,"Cargo.lock":"",...extra})};
};

real("a lock that is current for the loadable members stays as captured and the broken member is named",async()=>{
 const{root,files:list}=stage(),lines:string[]=[],before=readFileSync(join(root,"Cargo.lock"),"utf8");
 try{
  const changed=await settleSnapshotCargoLocksV1({stage:root,files:list,signal:new AbortController().signal,onEvent:line=>lines.push(line),memo:false,strict:true,language:"en"});
  expect(changed).toEqual([]);
  expect(readFileSync(join(root,"Cargo.lock"),"utf8")).toBe(before);
  expect(lines.join("\n")).toContain("crates/bad (unreadable)");
  expect(lines.join("\n")).toContain("stays as captured");
 }finally{rmSync(root,{recursive:true,force:true});rmSync(join(dirname(root),".closed-lock"),{recursive:true,force:true});}
});
real("a lock a loadable member has outgrown refuses a strict capture naming the broken member",async()=>{
 const{root,files:list}=stage({"crates/lib/Cargo.toml":crate("lib",`[dependencies]\napp={path="../app"}\n`)});
 try{
  await expect(settleSnapshotCargoLocksV1({stage:root,files:list,signal:new AbortController().signal,memo:false,strict:true,language:"en"})).rejects.toThrow(/crates\/bad \(unreadable\)/u);
 }finally{rmSync(root,{recursive:true,force:true});rmSync(join(dirname(root),".closed-lock"),{recursive:true,force:true});}
});
