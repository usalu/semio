import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {closeDirectCargoV1,loadableSelectionV1,lockCurrentForLoadableV1,tolerantMembersV1} from "../../🧰️direct/🟦️.ts";
import {brokenSweepOnceV1,type BrokenSweepPortsV1} from "../../../💥️broken/🏃️sweep/🟦️.ts";
import {storeGateV1} from "../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {rustWarningTargetScope} from "../../../../🎛️commands/✅️verify/🦀️rust-warnings/🟦️.ts";
import {runOwnedCommand} from "../../../../../../../../🔨️modules/🏃️process/🎛️owned-execution/🟦️.ts";
import cases from "./🔣️.json" with {type:"json"};

/** 🧪️ Contract: a direct Cargo spawn, a lock settle and a sweep of a workspace with a member Cargo cannot load proceed for everything outside that member; the member scan agrees with an independent Python reading and, where nothing is broken, with `cargo metadata`.
 * @see ./🐍️.py */
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
function findCargo():string|undefined{
 if(process.env.SEMIO_TEST_CARGO)return process.env.SEMIO_TEST_CARGO;
 const base=join(process.env.RUSTUP_HOME??join(homedir(),".rustup"),"toolchains");
 try{
  const channel=/^channel\s*=\s*"([^"]+)"/mu.exec(readFileSync(join(fileURLToPath(new URL("../../../../../../../../../",import.meta.url)),"rust-toolchain.toml"),"utf8"))?.[1],name=readdirSync(base).find(row=>channel!==undefined&&row.startsWith(channel));
  if(name!==undefined&&existsSync(join(base,name,"bin","cargo")))return join(base,name,"bin","cargo");
 }catch{}
 try{const name=readdirSync(base).find(row=>row.startsWith("stable"));if(name!==undefined)return join(base,name,"bin","cargo");}catch{}
 return undefined;
}
const cargo=findCargo(),real=cargo===undefined||process.platform==="win32"?test.skip:test;
const environment=(home:string)=>({...Object.fromEntries(Object.entries(process.env).filter(([name])=>!/^(RUSTC|RUSTC_WRAPPER|RUSTC_WORKSPACE_WRAPPER|RUSTFLAGS|RUSTDOC|CARGO_.*|SEMIO_.*)$/u.test(name))),HOME:home,CARGO_HOME:join(homedir(),".cargo"),CARGO_NET_OFFLINE:"true",PATH:`${dirname(cargo??"")}:${process.env.PATH}`,RUSTC:join(dirname(cargo??""),"rustc")}) as Record<string,string>;
const run=(args:readonly string[],cwd:string)=>spawnSync(cargo!,[...args],{cwd,encoding:"utf8",maxBuffer:64*1024*1024,env:environment(join(cwd,".home"))});
function write(root:string,files:Readonly<Record<string,string>>):void{for(const [path,text] of Object.entries(files)){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);}}
const make=(listed:Readonly<Record<string,string|undefined>>)=>{const files=Object.fromEntries(Object.entries(listed).flatMap(([path,text])=>text===undefined?[]:[[path,text]]));const root=realpathSync(mkdtempSync(join(process.platform==="win32"?tmpdir():"/tmp","direct-")));scratch.push(root,root+"-gen");write(root,files);return root;};
const crate=(name:string,body="")=>`[package]\nname="${name}"\nversion="0.1.0"\nedition="2021"\n${body}\n`;

function brokenWorkspace():string{
 const root=make({
  "Cargo.toml":`[workspace]\nresolver="2"\nmembers=["crates/*"]\n`,
  "crates/app/Cargo.toml":crate("app",`[dependencies]\nlib={path="../lib"}\n`),"crates/app/src/lib.rs":"pub fn f()->u32{lib::f()}\n",
  "crates/lib/Cargo.toml":crate("lib"),"crates/lib/src/lib.rs":"pub fn f()->u32{1}\n",
  "crates/lone/Cargo.toml":crate("lone"),"crates/lone/src/lib.rs":"pub fn f()->u32{2}\n",
  "crates/bad/Cargo.toml":"[package\nname=",
 });
 const good=make({"Cargo.toml":`[workspace]\nresolver="2"\nmembers=["crates/*"]\n`,"crates/app/Cargo.toml":crate("app",`[dependencies]\nlib={path="../lib"}\n`),"crates/app/src/lib.rs":"","crates/lib/Cargo.toml":crate("lib"),"crates/lib/src/lib.rs":"","crates/lone/Cargo.toml":crate("lone"),"crates/lone/src/lib.rs":""});
 const locked=run(["generate-lockfile","--offline","--manifest-path",join(good,"Cargo.toml")],good);
 if(locked.status!==0)throw Error(locked.stderr);
 writeFileSync(join(root,"Cargo.lock"),readFileSync(join(good,"Cargo.lock")));
 return root;
}

const python=()=>{const answer=spawnSync("uv",["run","--no-project","--python","3.12","python","-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(cases),encoding:"utf8"});if(answer.status!==0)throw Error(answer.stderr);return JSON.parse(answer.stdout) as {packages:string[][];faults:string[][]}[];};
const shape=(value:NonNullable<ReturnType<typeof tolerantMembersV1>>)=>({packages:value.packages.map(row=>[row.name,row.directory]).sort(),faults:value.faults.map(row=>[row.directory,row.reason]).sort()});

test("the member scan gives the cases' packages and faults and agrees with the independent Python reading",()=>{
 const oracle=python();
 cases.members.forEach((row,index)=>{
  const root=make(row.files),found=tolerantMembersV1(root);
  expect(found).toBeDefined();
  expect(shape(found!)).toEqual({packages:[...row.packages].sort(),faults:[...row.faults].sort()});
  expect(shape(found!)).toEqual(oracle[index]!);
 });
});
test("a workspace manifest that cannot be read has no member scan",()=>{expect(tolerantMembersV1(make({"Cargo.toml":"[workspace\n"}))).toBeUndefined();});
test("the selection of every loadable member replaces --workspace only when a member is broken",()=>{
 for(const row of cases.selection){
  const members={packages:row.packages.map(name=>({name,directory:name})),faults:Array.from({length:row.faults},(_,index)=>({directory:"x"+index,reason:"missing" as const}))};
  expect(loadableSelectionV1(row.args,members)).toEqual(row.expected);
 }
});
real("without a broken member the scan names the members cargo metadata names",()=>{
 const row=cases.members[1]!,root=make(row.files),found=tolerantMembersV1(root)!;
 write(root,{"src/lib.rs":""});
 for(const [name,directory] of row.packages.map(([name,directory])=>[name,directory] as const))if(directory!=="."&&!existsSync(join(root,directory,"src")))write(root,{[`${directory}/src/lib.rs`]:""});
 const answer=run(["metadata","--no-deps","--format-version=1","--offline","--manifest-path",join(root,"Cargo.toml")],root);
 expect(answer.status).toBe(0);
 expect((JSON.parse(answer.stdout).packages as {name:string}[]).map(row=>row.name).sort()).toEqual(found.packages.map(row=>row.name).sort());
});
real("a glob match without a manifest is no member and an unparsable one is a fault, as cargo says",()=>{
 const row=cases.members[0]!,root=make(row.files);
 const answer=run(["metadata","--no-deps","--format-version=1","--offline","--manifest-path",join(root,"Cargo.toml")],root);
 expect(answer.status).not.toBe(0);
 expect(answer.stderr).toMatch(/failed to load manifest for workspace member|failed to parse manifest/u);
});
real("whole cargo refuses the workspace with a broken member, the closed spawn checks the crates outside it and rebases the output",()=>{
 const root=brokenWorkspace(),args=["check","--manifest-path",join(root,"Cargo.toml"),"-p","app","--message-format=json","--offline"];
 const whole=run(args,root);
 expect(whole.status).not.toBe(0);
 const direct=closeDirectCargoV1({root,cwd:root,args,environment:environment(join(root,".home")),directory:root+"-gen"});
 expect(direct.closed).toBe(true);
 expect(direct.args).toContain("--locked");
 expect(direct.args.join(" ")).not.toContain("bad");
 const answer=run(direct.args,root);
 expect(answer.status).toBe(0);
 const rebaser=direct.rewrite!(),text=rebaser.push(answer.stdout)+rebaser.flush();
 expect(answer.stdout).toContain("-gen/");
 expect(text).not.toContain("-gen/");
 expect(text).toContain(root+"/crates/app/src/lib.rs");
});
real("a direct spawn that selects no crates stays whole and says nothing",()=>{
 const root=brokenWorkspace(),direct=closeDirectCargoV1({root,cwd:root,args:["metadata","--format-version=1"],environment:environment(join(root,".home")),directory:root+"-gen"});
 expect(direct.closed).toBe(false);
 expect(direct.args).toEqual(["metadata","--format-version=1"]);
});
real("the lock of a workspace with a broken member is current for every loadable member, and stale when a loadable manifest asks for more",()=>{
 const root=brokenWorkspace(),input={root,workspace:root,environment:environment(join(root,".home")),directory:root+"-gen"};
 const current=lockCurrentForLoadableV1(input);
 expect(current.current).toBe(true);
 expect(current.faults).toEqual([{directory:"crates/bad",reason:"unreadable"}]);
 write(root,{"crates/lone/Cargo.toml":crate("lone",`[dependencies]\nlib={path="../lib"}\n`)});
 const stale=lockCurrentForLoadableV1(input);
 expect(stale.current).toBe(false);
 expect(stale.reason).toBe("lock");
});
real("the sweep selection of every loadable member checks the whole workspace but the broken member",()=>{
 const root=brokenWorkspace(),members=tolerantMembersV1(root)!,args=loadableSelectionV1(["check","--manifest-path",join(root,"Cargo.toml"),"--workspace","--message-format=json","--offline"],members);
 expect(args).not.toContain("--workspace");
 const direct=closeDirectCargoV1({root,cwd:root,args,environment:environment(join(root,".home")),directory:root+"-gen"});
 expect(direct.closed).toBe(true);
 const answer=run(direct.args,root),built=new Set(answer.stdout.split("\n").filter(line=>line.startsWith("{")).map(line=>JSON.parse(line)).filter(message=>message.reason==="compiler-artifact").map(message=>String(message.target.name)));
 expect(answer.status).toBe(0);
 expect([...built].sort()).toEqual(["app","lib","lone"]);
});

test("the broken sweep of the whole workspace checks every loadable crate when one manifest cannot be loaded and files that crate as broken",async()=>{
 const root=make({"Cargo.toml":`[workspace]\nresolver="2"\nmembers=["crates/*"]\n`,"crates/a/Cargo.toml":crate("a"),"crates/b/Cargo.toml":crate("b"),"crates/bad/Cargo.toml":"[package\nname="}),store=join(root,"store"),calls:string[][]=[];
 mkdirSync(store,{recursive:true});await storeGateV1.settle(store);
 const ports:BrokenSweepPortsV1={now:()=>1_000_000,notice:()=>{},languages:["en"],sleep:async()=>{},snapshot:async path=>({root:path,digest:"sha256:"+"cd".repeat(32)}),index:()=>({byDirectory:new Map([["crates/a","a"],["crates/b","b"],["crates/bad","bad"]]),dependencies:new Map()}),typescriptIndex:()=>({byDirectory:new Map(),dependencies:new Map()}),check:async request=>{calls.push([...request.argv]);return {code:0,stdout:"",stderr:""};}};
 const answer=await brokenSweepOnceV1({root,origin:"g1-m01",store},ports);
 expect(answer.mode).toBe("workspace");
 expect(calls[0]).not.toContain("--workspace");
 expect(calls[0]!.slice(calls[0]!.indexOf("-p"))).toEqual(["-p","a","-p","b"]);
 const row=answer.board.rows.find(row=>row.crate==="bad")!;
 expect(row.status).toBe("broken");
 expect(row.firstError?.message).toContain("crates/bad");
 expect(answer.board.rows.find(row=>row.crate==="a")!.status).toBe("ok");
});

test("rust-warnings with explicit crates makes no member scan, without them a broken member refuses the scope",()=>{
 const root=make({"Cargo.toml":`[workspace]\nmembers=["crates/*"]\n`,"crates/a/Cargo.toml":crate("a"),"crates/bad/Cargo.toml":"[package\nname="});
 for(const target of ["native","wasm32-wasip2","wasm32-unknown-unknown"])expect(rustWarningTargetScope(root,target,["a","a"]).packages).toEqual(["a"]);
 expect(()=>rustWarningTargetScope(root,"wasm32-wasip2")).toThrow();
});

real("runOwnedCommand with the rewriter of a closed spawn shows only checkout paths in the stream it reads",async()=>{
 const root=brokenWorkspace(),args=["check","--manifest-path",join(root,"Cargo.toml"),"-p","app","--message-format=json","--offline"],direct=closeDirectCargoV1({root,cwd:root,args,environment:environment(join(root,".home")),directory:root+"-gen"});
 expect(direct.closed).toBe(true);
 const lines:string[]=[];
 await runOwnedCommand(cargo!,[...direct.args],root,"direct-test",120_000,{env:environment(join(root,".home")),stdout:"ignore",onLine:line=>lines.push(line),rewrite:direct.rewrite!});
 const text=lines.join("\n");
 expect(text).toContain("Checking app v0.1.0 ("+root+"/crates/app)");
 expect(text).not.toContain("-gen/");
});
