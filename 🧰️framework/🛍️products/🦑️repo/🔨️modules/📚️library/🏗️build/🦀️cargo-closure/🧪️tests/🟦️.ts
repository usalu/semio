import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,existsSync,lstatSync,readlinkSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,statSync,utimesSync,writeFileSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {dirname,join,relative,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {manifestClosureV1} from "../../../⚡️caching/🦀️cargo/🧮️manifest-closure/🟦️.ts";
import {canonicalWorkspaceArgumentsV1} from "../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧭️remap/🟦️.ts";
import {pathSensitiveV1} from "../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧭️remap/🔍️embedding/🟦️.ts";
import {keyEnvironmentV1,linkedUnitV1,normalizeRustcArgumentsV1,parseRustcUnitV1,sha256V1} from "../../../⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🟦️.ts";
import {localKeyV1,portableRootsV1} from "../../../⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {ClosedWorkspaceRefusalV1,closedWorkspaceV1,materializeClosedWorkspaceV1,mirrorDeclarationV1,mirrorHeldV1,mirrorIntactV1,prunedLockV1,workspaceDirectoryV1} from "../🟦️.ts";
import {closeCargoInvocationV1,packageDirectoriesV1,rebaserV1,selectionOfV1,type ClosedInvocationV1} from "../🔌️invocation/🟦️.ts";
import lockCases from "./🧫️fixtures/🔣️lock.json" with {type:"json"};
import selectionCases from "./🧫️fixtures/🔣️selection.json" with {type:"json"};
import compilerless from "./🧫️fixtures/compilerless-settlement.json" with {type:"json"};

/** 🧪️ Contract: a Cargo command against the generated closed workspace gives the very units of the whole workspace (equal `-C metadata`, equal `extra-filename`, equal unit-cache keys, all units fresh in the target directory of the whole-workspace build), its lock equals the one Cargo writes for the closed manifest, and a missing or broken crate outside the closure refuses the whole workspace but never the closed one. Real cargo is the oracle. */
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

function findCargo():string|undefined{
 if(process.env.SEMIO_TEST_CARGO)return process.env.SEMIO_TEST_CARGO;
 const base=join(process.env.RUSTUP_HOME??join(homedir(),".rustup"),"toolchains");
 try{
  const channel=/^channel\s*=\s*"([^"]+)"/mu.exec(readFileSync(join(fileURLToPath(new URL("../../../../../../../../",import.meta.url)),"rust-toolchain.toml"),"utf8"))?.[1],name=readdirSync(base).find(row=>channel!==undefined&&row.startsWith(channel));
  if(name!==undefined&&existsSync(join(base,name,"bin","cargo")))return join(base,name,"bin","cargo");
 }catch{}
 try{const name=readdirSync(base).find(row=>row.startsWith("stable"));if(name!==undefined)return join(base,name,"bin","cargo");}catch{}
 return undefined;
}
const cargo=findCargo(),real=cargo===undefined?test.skip:test,posix=cargo===undefined||process.platform==="win32"?test.skip:test;

const plain=(home:string)=>({...Object.fromEntries(Object.entries(process.env).filter(([name])=>!/^(RUSTC|RUSTC_WRAPPER|RUSTC_WORKSPACE_WRAPPER|RUSTFLAGS|RUSTDOC|CARGO_.*|SEMIO_.*)$/u.test(name))),HOME:home,CARGO_HOME:join(homedir(),".cargo"),PATH:`${dirname(cargo??"")}:${process.env.PATH}`});
function run(args:readonly string[],cwd:string,environment:Record<string,string>={}){
 return spawnSync(cargo!,[...args],{cwd,encoding:"utf8",maxBuffer:256*1024*1024,env:{...plain(join(cwd,".home")),RUSTC:join(dirname(cargo!),"rustc"),...environment}});
}
function write(root:string,files:Readonly<Record<string,string>>):void{for(const [path,text] of Object.entries(files)){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);}}
const crate=(name:string,body="",extra="",version="0.1.0")=>`[package]\nname="${name}"\nversion="${version}"\nedition="2021"\n${extra}\n${body}\n`;
const member=(name:string,body="")=>`[package]\nname="${name}"\nversion.workspace=true\nedition.workspace=true\n[lints]\nworkspace=true\n${body}\n`;

function fixture():string{
 const root=realpathSync(mkdtempSync(join(process.platform==="win32"?tmpdir():"/tmp","closed-")));scratch.push(root);
 write(root,{
  "Cargo.toml":`[workspace]\nresolver="2"\nmembers=["crates/*"]\nexclude=["ext/foreign","ext/corelib"]\n[workspace.package]\nversion="0.3.0"\nedition="2021"\n[workspace.dependencies]\nshared={path="libs/shared"}\nghost={path="libs/ghost"}\n[workspace.lints.rust]\nunused="allow"\n[profile.dev]\nopt-level=1\n[profile.dev.package."*"]\nopt-level=2\n`,
  "crates/app/Cargo.toml":member("app",`[dependencies]\nlib={path="../lib"}\nshared={workspace=true}\nforeign-core={path="../../ext/foreign/core"}\nderive={path="../../libs/derive"}\n[dev-dependencies]\ntestkit={path="../../libs/testkit"}\n`),
  "crates/app/build.rs":`fn main(){println!("cargo:rustc-env=BUILT=1");}\n`,
  "crates/app/src/lib.rs":`pub fn f()->u32{lib::f()+shared::f()+foreign_core::f()+derive::id!(1)}\n`,
  "crates/lib/Cargo.toml":member("lib",`[dependencies]\nleaf={path="../../libs/leaf"}\ndup={path="../../libs/dup1"}\n`),
  "crates/lib/src/lib.rs":`pub fn f()->u32{leaf::f()+dup::f()}\n`,
  "crates/other/Cargo.toml":member("other",`[dependencies]\ndup={path="../../libs/dup1"}\n`),
  "crates/other/src/lib.rs":`pub fn f()->u32{dup::f()}\n`,
  "crates/embedder/Cargo.toml":member("embedder"),
  "crates/embedder/src/lib.rs":`pub const DIR:&str=env!("CARGO_MANIFEST_DIR");\n`,
  "ext/corelib/Cargo.toml":crate("corelib",'[dependencies]\nderive_impl={path="../../libs/derive_impl",optional=true}\n[features]\nderive=["dep:derive_impl"]\n[workspace]\n'),"ext/corelib/src/lib.rs":"",
  "libs/derive_impl/Cargo.toml":crate("derive_impl"),"libs/derive_impl/src/lib.rs":"",
  "crates/featured/Cargo.toml":member("featured",'[dependencies]\ncorelib={path="../../ext/corelib",features=["derive"]}\n'),"crates/featured/src/lib.rs":"",
  "crates/plain/Cargo.toml":member("plain",'[dependencies]\ncorelib={path="../../ext/corelib"}\n'),"crates/plain/src/lib.rs":"",
  "libs/leaf/Cargo.toml":crate("leaf"),"libs/leaf/src/lib.rs":"pub fn f()->u32{1}\n",
  "libs/shared/Cargo.toml":crate("shared"),"libs/shared/src/lib.rs":"pub fn f()->u32{2}\n",
  "libs/testkit/Cargo.toml":crate("testkit","[dev-dependencies]\nkitdev={path=\"../kitdev\"}\n"),"libs/testkit/src/lib.rs":"",
  "libs/kitdev/Cargo.toml":crate("kitdev"),"libs/kitdev/src/lib.rs":"",
  "libs/dup1/Cargo.toml":crate("dup","","","1.0.0"),"libs/dup1/src/lib.rs":"pub fn f()->u32{3}\n",
  "libs/derive/Cargo.toml":crate("derive","[lib]\nproc-macro=true\n"),"libs/derive/src/lib.rs":`use proc_macro::TokenStream;\n#[proc_macro]\npub fn id(input:TokenStream)->TokenStream{input}\n`,
  "ext/foreign/Cargo.toml":`[workspace]\nmembers=["core"]\n[workspace.package]\nversion="9.9.9"\nedition="2021"\n`,
  "ext/foreign/core/Cargo.toml":`[package]\nname="foreign-core"\nversion.workspace=true\nedition.workspace=true\n[dependencies]\nleaf={path="../../../libs/leaf"}\n`,
  "ext/foreign/core/src/lib.rs":"pub fn f()->u32{leaf::f()}\n",
 });
 const locked=run(["generate-lockfile","--offline","--manifest-path",join(root,"Cargo.toml")],root);
 if(locked.status!==0)throw Error(locked.stderr);
 const foreign=run(["generate-lockfile","--offline","--manifest-path",join(root,"ext/foreign/Cargo.toml")],root);
 if(foreign.status!==0)throw Error(foreign.stderr);
 return root;
}

function closed(root:string,args:readonly string[],extra:Partial<Parameters<typeof closeCargoInvocationV1>[0]>={}):ClosedInvocationV1{
 const answer=closeCargoInvocationV1({root,cwd:root,args,environment:{...plain(join(root,".home")),RUSTC:join(dirname(cargo!),"rustc")},directory:join(root,"..",`gen-${process.pid}`),...extra});
 scratch.push(join(root,"..",`gen-${process.pid}`));
 if(answer.kind!=="closed")throw Error(answer.notice);
 return answer;
}
const manifestOf=(root:string,directory:string)=>join(root,directory,"Cargo.toml");
const metadata=(manifest:string,cwd:string,extra:readonly string[]=[])=>{const answer=run(["metadata","--format-version=1","--offline","--locked","--manifest-path",manifest,...extra],cwd);return answer;};
const names=(text:string,root:string)=>{const data=JSON.parse(text.split(root).join("<R>"));return {data};};

real("lock settlement bypasses compiler wrappers and preserves the selected package",()=>{
 const root=fixture(),manifest=manifestOf(root,"crates/"+compilerless.package);
 const missing=join(root,"missing-compiler");
 write(root,{".cargo/config.toml":`[build]\nrustc = ${JSON.stringify(missing)}\n`});
 const environment={...plain(join(root,".home")),...Object.fromEntries(compilerless.wrappers.map(name=>[name,join(root,"missing-wrapper")]))};
 const answer=closed(root,["check","-p",compilerless.package,"--manifest-path",manifest],{environment});
 const oracle=metadata(selectionOfV1(answer.args)!.manifest!,root);
 expect(oracle.status,oracle.stderr).toBe(0);
 expect(JSON.parse(oracle.stdout).packages.some((row:{name:string})=>row.name===compilerless.package)).toBe(true);
});

test("the lock pruned to a closure equals the expected text and the independent Python oracle",()=>{
 const python=spawnSync("uv",["run","--no-project","--python","3.12","python","-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(lockCases),encoding:"utf8"});
 expect(python.status,python.stderr).toBe(0);
 const oracle=JSON.parse(python.stdout) as string[];
 lockCases.forEach((row,index)=>{expect(prunedLockV1(row.lock,new Set(row.members)),row.name).toBe(row.expected);expect(oracle[index],row.name).toBe(row.expected);});
});

test("a lock with an unknown shape or an ambiguous reference refuses",()=>{
 expect(()=>prunedLockV1("version = 4\n[metadata]\nx = 1\n",new Set())).toThrow(ClosedWorkspaceRefusalV1);
 expect(()=>prunedLockV1("version = 4\n\n[[package]]\nname = \"a\"\nversion = \"1.0.0\"\ndependencies = [\n \"b\",\n]\n",new Set(["a"]))).toThrow(ClosedWorkspaceRefusalV1);
});

test("the argument vector gives its selection, the whole workspace and the lock, as the cases say",()=>{
 for(const row of selectionCases){const answer=selectionOfV1(row.args);if(row.expected===null)expect(answer,row.name).toBeUndefined();else expect(answer,row.name).toEqual(row.expected);}
});

test("the rebaser rewrites the generated root in every spelling and chunking, and holds back only a possible prefix",()=>{
 const from="/c/.cache/w/ab12",to="/c",text=`{"manifest_path":"${from}/x/Cargo.toml"} ${from}/y ${from}${from}/z /c/.cache/w/ab1 and /c/other\n`;
 const expected=`{"manifest_path":"${to}/x/Cargo.toml"} ${to}/y ${to}${to}/z /c/.cache/w/ab1 and /c/other\n`;
 for(let cut=0;cut<=text.length;cut++){const rebaser=rebaserV1(from,to);expect(rebaser.push(text.slice(0,cut))+rebaser.push(text.slice(cut))+rebaser.flush()).toBe(expected);}
 const slow=rebaserV1(from,to);let out="";for(const character of text)out+=slow.push(character);expect(out+slow.flush()).toBe(expected);
 const emoji=rebaserV1("/c/🧬/.cache/w/ab12","/c/🧬"),encoded='{"package_id":"path+file:///c/%F0%9F%A7%AC/.cache/w/ab12/%F0%9F%A6%80/x#a@0.1.0","path":"/c/🧬/.cache/w/ab12/🦀/x"}',decoded='{"package_id":"path+file:///c/%F0%9F%A7%AC/%F0%9F%A6%80/x#a@0.1.0","path":"/c/🧬/🦀/x"}';
 for(let cut=0;cut<=encoded.length;cut++){const part=rebaserV1("/c/🧬/.cache/w/ab12","/c/🧬");expect(part.push(encoded.slice(0,cut))+part.push(encoded.slice(cut))+part.flush(),String(cut)).toBe(decoded);}
 expect(emoji.push(encoded)+emoji.flush()).toBe(decoded);
 const windows=rebaserV1("C:\\w\\ab","C:\\r");expect(windows.push('{"p":"C:\\\\w\\\\ab\\\\x","q":"C:\\w\\ab\\y"}')+windows.flush()).toBe('{"p":"C:\\\\r\\\\x","q":"C:\\r\\y"}');
});

real("the generated lock equals the lock Cargo writes for the generated manifest, in every closure of the fixture",()=>{
 const root=fixture();
 for(const roots of [["crates/app"],["crates/lib"],["crates/other"],["crates/app","crates/other"],["libs/dup1"]]){
  const closure=manifestClosureV1(root,roots,{scope:"package",tests:"all"}),workspace=closedWorkspaceV1({root,workspace:root,closure}),made=materializeClosedWorkspaceV1(workspace,join(root,"..",`gen-${process.pid}`),manifest=>{const settled=run(["metadata","--format-version=1","--offline","--manifest-path",manifest],root);if(settled.status!==0)throw Error(settled.stderr);});
  const copy=mkdtempSync(join(tmpdir(),"closed-lock-"));scratch.push(copy);
  writeFileSync(join(copy,"Cargo.toml"),readFileSync(made.manifest,"utf8"));
  for(const entry of readdirSync(made.root))if(entry!=="Cargo.toml"&&entry!=="Cargo.lock")spawnSync("ln",["-s",join(made.root,entry),join(copy,entry)]);
  const generated=run(["generate-lockfile","--offline","--manifest-path",join(copy,"Cargo.toml")],copy);
  expect(generated.status,generated.stderr).toBe(0);
  expect(readFileSync(join(made.root,"Cargo.lock"),"utf8"),roots.join(",")).toBe(readFileSync(join(copy,"Cargo.lock"),"utf8"));
  expect(workspace.lock,roots.join(",")).toBe(readFileSync(join(copy,"Cargo.lock"),"utf8"));
 }
});

real("the closed workspace resolves the closure exactly as the whole workspace does",()=>{
 const root=fixture(),answer=closed(root,["metadata-free"].length?["check","-p","app"]:[]),full=metadata(manifestOf(root,"crates/app"),root),narrow=metadata(join(answer.generated,"crates/app/Cargo.toml"),root);
 expect(full.status,full.stderr).toBe(0);expect(narrow.status,narrow.stderr).toBe(0);
 const whole=JSON.parse(full.stdout),small=JSON.parse(narrow.stdout.split(answer.generated).join(root)),pick=(data:any)=>{
  const byId=new Map<string,any>(data.packages.map((row:any)=>[row.id,row]));
  return data.packages.filter((row:any)=>answer.workspace.crates.includes(relative(root,dirname(row.manifest_path))||".")).map((row:any)=>({name:row.name,version:row.version,manifest:row.manifest_path,features:row.features,edition:row.edition,id:row.id,deps:row.dependencies.map((dep:any)=>[dep.name,dep.kind,dep.req,dep.rename])})).sort((a:any,b:any)=>a.manifest<b.manifest?-1:1).concat(data.resolve.nodes.filter((row:any)=>byId.has(row.id)&&answer.workspace.crates.includes(relative(root,dirname(byId.get(row.id).manifest_path))||".")).map((row:any)=>({node:row.id,deps:row.deps.map((dep:any)=>[dep.name,dep.pkg,dep.dep_kinds]),features:row.features})));
 };
 expect(pick(small)).toEqual(pick(whole));
 expect(answer.workspace.members).toEqual(["crates/app","crates/lib","libs/derive","libs/dup1","libs/kitdev","libs/leaf","libs/shared","libs/testkit"]);
 expect(readFileSync(answer.generated+"/Cargo.toml","utf8")).toContain('exclude = ["ext/foreign/core"]');
 expect(answer.workspace.crates).toEqual(["crates/app","crates/lib","ext/foreign/core","libs/derive","libs/dup1","libs/kitdev","libs/leaf","libs/shared","libs/testkit"]);
});

real("a missing member and a broken crate refuse the whole workspace and never the closed one",()=>{
 const root=fixture(),before=closed(root,["check","-p","app"]);
 write(root,{"crates/broken/Cargo.toml":"this is = not [toml\n","crates/broken/src/lib.rs":"","Cargo.toml":readFileSync(join(root,"Cargo.toml"),"utf8").replace('members=["crates/*"]','members=["crates/*","missing/member"]')});
 const whole=run(["check","--locked","--offline","--manifest-path",manifestOf(root,"crates/app"),"-p","app"],root,{CARGO_TARGET_DIR:join(root,"..","tw")});
 expect(whole.status).not.toBe(0);expect(whole.stderr).toMatch(/broken|missing/u);
 const answer=closed(root,["check","--offline","-p","app","--manifest-path",manifestOf(root,"crates/app")]);
 const narrow=run(answer.args,root,{CARGO_TARGET_DIR:join(root,"..","tc")});
 expect(narrow.status,narrow.stderr).toBe(0);
 expect(answer.workspace.digest).toBe(before.workspace.digest);
 expect(answer.args).toContain("--locked");
 expect(answer.receipt(0).status).toBe(0);
});

real("a lock that needs an update is refused as it is in the whole workspace: the closed workspace is not entered and the whole one refuses",()=>{
 const root=fixture();
 write(root,{"libs/leaf/Cargo.toml":crate("leaf",`[dependencies]\nshared={path="../shared"}\n`)});
 const answer=closeCargoInvocationV1({root,cwd:root,args:["check","-p","app","--manifest-path",manifestOf(root,"crates/app")],environment:{...plain(join(root,".home")),RUSTC:join(dirname(cargo!),"rustc")},directory:join(root,"..",`gen-${process.pid}`)});
 scratch.push(join(root,"..",`gen-${process.pid}`));
 expect(answer.kind).toBe("full");expect(answer.kind==="full"&&answer.reason).toBe("lock");expect(answer.notice).toMatch(/lock file.*\/.*Lock-Datei/su);
 const whole=run(["check","--locked","--offline","--manifest-path",manifestOf(root,"crates/app"),"-p","app"],root,{CARGO_TARGET_DIR:join(root,"..","tw")});
 expect(whole.status).not.toBe(0);expect(whole.stderr).toMatch(/(lock file.*needs to be updated|cannot update the lock file)/su);
});

type Record_={cwd:string;args:string[];env:Record<string,string>};
function recorder(root:string,name:string):{wrapper:string;file:string}{
 const file=join(root,"..",`${name}.jsonl`),wrapper=join(root,"..",`${name}.ts`),remap=fileURLToPath(new URL("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧭️remap/🟦️.ts",import.meta.url));
 writeFileSync(wrapper,`#!${process.execPath}\nimport {spawnSync} from "node:child_process";import {appendFileSync} from "node:fs";import {canonicalWorkspaceArgumentsV1} from ${JSON.stringify(remap)};\nconst [rustc,...args]=process.argv.slice(2);let argv=args;\nif(args.includes("--crate-name")&&args.includes("--out-dir")){appendFileSync(${JSON.stringify(file)},JSON.stringify({cwd:process.cwd(),args,env:process.env})+"\\n");argv=[...canonicalWorkspaceArgumentsV1(args,process.cwd())];}\nprocess.exit(spawnSync(rustc,argv,{stdio:"inherit"}).status??1);\n`);
 chmodSync(wrapper,0o755);scratch.push(file,wrapper);
 return {wrapper,file};
}
const records=(file:string):Record_[]=>readFileSync(file,"utf8").split("\n").filter(Boolean).map(line=>JSON.parse(line));
const extraOf=(args:readonly string[])=>args.find(argument=>argument.startsWith("extra-filename="))??"";
const metadataOf=(args:readonly string[])=>args.find(argument=>argument.startsWith("metadata="))??"";
const keyMemo=new Map<string,string>();
function keyOf(row:Record_,all:readonly Record_[],bytes=true):string{
 const memo=JSON.stringify([row.cwd,row.args,bytes]),known=keyMemo.get(memo);if(known!==undefined)return known;const key=computeKey(row,all,bytes);keyMemo.set(memo,key);return key;
}
function computeKey(row:Record_,all:readonly Record_[],bytes:boolean):string{
 const environment:Record<string,string>={...row.env,PWD:row.cwd},args=canonicalWorkspaceArgumentsV1(row.args,row.cwd),unit=parseRustcUnitV1(args),digests=new Map<string,string>();
 for(const extern of unit.externs)if(extern.path!==""){
  const producer=all.find(other=>{const parsed=parseRustcUnitV1(other.args),suffix=extraOf(other.args).slice("extra-filename=".length);return parsed.crateName===extern.name&&!parsed.crateTypes.includes("bin")&&suffix!==""&&extern.path.includes(suffix);});
  digests.set(extern.path,bytes?sha256V1(readFileSync(resolve(row.cwd,extern.path))):producer===undefined?"missing":keyOf(producer,all,false));
 }
 const input={toolchain:"t",normalized:normalizeRustcArgumentsV1(args,digests,undefined),externs:unit.externs.map(extern=>({name:extern.flags+extern.name,sha256:extern.path===""?"builtin":digests.get(extern.path)!})),sourceSha256:sha256V1(readFileSync(resolve(row.cwd,unit.source))),environment:keyEnvironmentV1(environment,undefined,linkedUnitV1(unit))};
 const roots=portableRootsV1({cwd:row.cwd,workspace:undefined,hints:[environment.CARGO_MANIFEST_DIR,environment.PWD]}),sensitive=pathSensitiveV1({source:resolve(row.cwd,unit.source),manifest:environment.CARGO_MANIFEST_DIR,cwd:row.cwd,tests:args.includes("--test")});
 return localKeyV1(input,roots,sensitive)+(sensitive.length>0?" sensitive":"");
}
const unitName=(row:Record_)=>`${parseRustcUnitV1(row.args).crateName}:${parseRustcUnitV1(row.args).crateTypes.join(",")}:${row.args.includes("--test")?"test":"build"}`;

posix("every unit of a crate built in the closed workspace has the identity, the file name and the unit-cache key it has in the whole workspace",()=>{
 const root=fixture(),whole=recorder(root,"whole"),narrow=recorder(root,"closed"),answer=closed(root,["build","-p","app","--manifest-path",manifestOf(root,"crates/app")]);
 const full=run(["build","--locked","--offline","--manifest-path",manifestOf(root,"crates/app"),"-p","app"],root,{CARGO_TARGET_DIR:join(root,"..","tw"),RUSTC_WRAPPER:whole.wrapper});
 expect(full.status,full.stderr).toBe(0);
 const small=run(answer.args,root,{CARGO_TARGET_DIR:join(root,"..","tc"),RUSTC_WRAPPER:narrow.wrapper});
 expect(small.status,small.stderr).toBe(0);
 const left=records(whole.file),right=records(narrow.file),index=(rows:Record_[])=>new Map(rows.map(row=>[unitName(row)+":"+extraOf(row.args),row]));
 expect([...index(right).keys()].sort()).toEqual([...index(left).keys()].sort());
 expect(left.length).toBeGreaterThanOrEqual(8);
 const inside=right.filter(row=>row.cwd===answer.generated);expect(inside.length).toBe(right.length);
 for(const [name,row] of index(left)){
  const other=index(right).get(name)!,neutral=(text:string,base:string)=>text.split(base).join("<R>").split(join(root,"..","tw")).join("<T>").split(join(root,"..","tc")).join("<T>");
  expect(metadataOf(other.args),name).toBe(metadataOf(row.args));
  expect(extraOf(other.args),name).toBe(extraOf(row.args));
  expect(neutral(JSON.stringify(other.args),answer.generated),name).toBe(neutral(JSON.stringify(row.args),root));
  expect(keyOf(other,right,false),name).toBe(keyOf(row,left,false));
  const out=(record:Record_,target:string)=>{const unit=parseRustcUnitV1(record.args);return unit.crateTypes.includes("rlib")?join(target,"debug","deps",`lib${unit.crateName}${extraOf(record.args).slice("extra-filename=".length)}.rlib`):undefined;};
  const was=out(row,join(root,"..","tw")),now=out(other,join(root,"..","tc"));
  if(was!==undefined)expect(sha256V1(readFileSync(now!)),name).toBe(sha256V1(readFileSync(was)));
 }
 const fresh=run([...answer.args.filter(argument=>argument!=="--message-format=json"),"--message-format=json"],root,{CARGO_TARGET_DIR:join(root,"..","tw")});
 expect(fresh.status,fresh.stderr).toBe(0);
 const messages=fresh.stdout.split("\n").filter(Boolean).map(line=>JSON.parse(line)).filter(message=>message.reason==="compiler-artifact");
 expect(messages.length).toBeGreaterThanOrEqual(8);expect(messages.every((message:any)=>message.fresh===true)).toBe(true);
});

posix("a crate outside the workspace root keeps its key although Cargo hashes its path into another unit identity; a crate that embeds its manifest directory is keyed on real paths",()=>{
 const root=fixture(),whole=recorder(root,"foreign-whole"),narrow=recorder(root,"foreign-closed"),manifest=manifestOf(root,"ext/foreign/core"),answer=closed(root,["build","--manifest-path",manifest]);
 expect(answer.workspace.workspace).toBe("ext/foreign");expect(answer.workspace.members).toEqual(["core"]);expect(answer.workspace.crates).toEqual(["ext/foreign/core","libs/leaf"]);
 const full=run(["build","--locked","--offline","--manifest-path",manifest],root,{CARGO_TARGET_DIR:join(root,"..","fw"),RUSTC_WRAPPER:whole.wrapper});expect(full.status,full.stderr).toBe(0);
 const small=run(answer.args,root,{CARGO_TARGET_DIR:join(root,"..","fc"),RUSTC_WRAPPER:narrow.wrapper});expect(small.status,small.stderr).toBe(0);
 const left=records(whole.file),right=records(narrow.file);
 expect(right.map(unitName).sort()).toEqual(left.map(unitName).sort());
 for(const row of left){const other=right.find(candidate=>unitName(candidate)===unitName(row))!;expect(keyOf(other,right,false),unitName(row)).toBe(keyOf(row,left,false));if(unitName(row).startsWith("leaf:"))expect(metadataOf(other.args)).not.toBe(metadataOf(row.args));}
 const embed=closed(root,["build","-p","embedder","--manifest-path",manifestOf(root,"crates/embedder")]),w2=recorder(root,"embed-whole"),n2=recorder(root,"embed-closed");
 expect(run(["build","--locked","--offline","--manifest-path",manifestOf(root,"crates/embedder"),"-p","embedder"],root,{CARGO_TARGET_DIR:join(root,"..","ew"),RUSTC_WRAPPER:w2.wrapper}).status).toBe(0);
 expect(run(embed.args,root,{CARGO_TARGET_DIR:join(root,"..","ec"),RUSTC_WRAPPER:n2.wrapper}).status).toBe(0);
 const a=records(w2.file).map(row=>keyOf(row,records(w2.file),false)),b=records(n2.file).map(row=>keyOf(row,records(n2.file),false));
 expect(a.every(key=>key.endsWith(" sensitive"))).toBe(true);expect(b.every(key=>key.endsWith(" sensitive"))).toBe(true);expect(a).not.toEqual(b);
});

real("the generated directory is a mirror: links beside generated files, no link inside a mirrored directory, written once, collected when old",()=>{
 const root=fixture(),first=closed(root,["check","-p","app"]),second=closed(root,["check","-p","app"]);
 expect(second.generated).toBe(first.generated);
 expect(lstatSync(join(first.generated,"crates")).isSymbolicLink()).toBe(true);
 expect(lstatSync(join(first.generated,"Cargo.toml")).isSymbolicLink()).toBe(false);
 expect(existsSync(join(first.generated,".cache"))).toBe(false);
 expect(readdirSync(join(root,"crates")).sort()).toEqual(["app","lib","other","embedder","featured","plain"].sort());
 const foreign=closed(root,["check","--manifest-path",manifestOf(root,"ext/foreign/core")]);
 expect(lstatSync(join(foreign.generated,"ext")).isSymbolicLink()).toBe(false);
 expect(lstatSync(join(foreign.generated,"ext","foreign")).isSymbolicLink()).toBe(false);
 expect(lstatSync(join(foreign.generated,"ext","foreign","core")).isSymbolicLink()).toBe(true);
 expect(lstatSync(join(foreign.generated,"libs")).isSymbolicLink()).toBe(true);
 expect(readFileSync(join(foreign.generated,"ext","foreign","Cargo.toml"),"utf8")).toContain('members = ["core"]');
 expect(workspaceDirectoryV1(first.generated,join(first.generated,"crates/app/Cargo.toml"))).toBe(first.generated);
});

real("the selection falls back to the whole workspace with the reason, in both languages",()=>{
 const root=fixture(),ask=(args:readonly string[],extra:Record<string,string>={})=>{write(root,extra);return closeCargoInvocationV1({root,cwd:root,args,environment:{...plain(join(root,".home")),RUSTC:join(dirname(cargo!),"rustc")},directory:join(root,"..",`gen-${process.pid}`)});};
 scratch.push(join(root,"..",`gen-${process.pid}`));
 const reasonOf=(answer:ReturnType<typeof ask>)=>answer.kind==="full"?answer.reason:"closed";
 expect(reasonOf(ask(["update","--workspace"]))).toBe("command");
 expect(reasonOf(ask(["check","--workspace","--manifest-path",manifestOf(root,"crates/app")]))).toBe("workspace");
 expect(reasonOf(ask(["check"]))).toBe("virtual");
 expect(reasonOf(ask(["check","--manifest-path","nowhere/Cargo.toml"]))).toBe("manifest");
 expect(reasonOf(ask(["check","--manifest-path",join(root,"Cargo.toml")]))).toBe("virtual");
 expect(reasonOf(ask(["check","-p","nowhere","--manifest-path",manifestOf(root,"crates/app")]))).toBe("package");
 expect(reasonOf(ask(["check","--manifest-path",manifestOf(root,"../outside")]))).toBe("manifest");
 write(root,{"libs/leaf/Cargo.toml":crate("leaf","[dependencies]\nnowhere={path=\"../nowhere\"}\n")});
 const broken=ask(["check","-p","lib","--manifest-path",manifestOf(root,"crates/lib")]);
 expect(reasonOf(broken)).toBe("closure");expect(broken.notice).toContain(" / ");expect(broken.notice).toMatch(/closure.*\/.*Abschluss/su);
 write(root,{"libs/leaf/Cargo.toml":crate("leaf"),"Cargo.toml":readFileSync(join(root,"Cargo.toml"),"utf8")+"[patch.crates-io]\nx={path=\"libs/leaf\"}\n"});
 expect(reasonOf(ask(["check","-p","lib","--manifest-path",manifestOf(root,"crates/lib")]))).toBe("unsupported");
 expect(closeCargoInvocationV1({root,cwd:root,args:["check","-p","lib","--manifest-path",manifestOf(root,"crates/lib")],environment:plain(join(root,".home")),directory:join(root,"x".repeat(240))}).kind).toBe("full");
 expect(packageDirectoriesV1(root,root,["lib","app"])).toEqual(["crates/lib","crates/app"]);
 expect(packageDirectoriesV1(root,root,["lib","nowhere"])).toBeUndefined();
});

real("a feature that only a member outside the closure enables leaves the lock when Cargo settles it, and the locked closed build accepts the settled lock",()=>{
 const root=fixture(),plain=closed(root,["check","-p","plain","--manifest-path",manifestOf(root,"crates/plain")]),featured=closed(root,["check","-p","featured","--manifest-path",manifestOf(root,"crates/featured")]);
 const edge='name = "corelib"\nversion = "0.1.0"\ndependencies = [\n "derive_impl",\n]';
 expect(plain.workspace.lock).toContain(edge);
 expect(readFileSync(join(plain.generated,"Cargo.lock"),"utf8")).not.toContain(edge);
 expect(readFileSync(join(featured.generated,"Cargo.lock"),"utf8")).toContain(edge);
 for(const answer of [plain,featured]){const result=run(answer.args,root,{CARGO_TARGET_DIR:join(root,"..","tf")});expect(result.status,result.stderr).toBe(0);}
 const whole=run(["check","--locked","--offline","--manifest-path",manifestOf(root,"crates/plain"),"-p","plain"],root,{CARGO_TARGET_DIR:join(root,"..","tw")});expect(whole.status,whole.stderr).toBe(0);
});

real("every link of a mirror aliases its checkout path and the mirror declares that checkout root, so a compiler that crosses the links can expand the checkout path",()=>{
 const root=fixture(),directory=join(root,"..",`declared-${process.pid}`);scratch.push(directory);
 const closure=manifestClosureV1(root,["crates/app"],{scope:"package",tests:"all"}),workspace=closedWorkspaceV1({root,workspace:root,closure}),made=materializeClosedWorkspaceV1(workspace,directory);
 const declaration=JSON.parse(readFileSync(join(made.root,".semio-mirror.json"),"utf8"));
 expect(declaration).toEqual({schema:"semio.cargo.closed-workspace-mirror/v1",root:workspace.root});
 expect(readFileSync(join(made.root,".semio-mirror.json"),"utf8")).toBe(mirrorDeclarationV1(workspace));
 expect(workspace.chain[0]).not.toContain(".semio-mirror.json");
 const links:string[]=[],walk=(at:string)=>{for(const name of readdirSync(at)){const path=join(at,name),row=lstatSync(path);if(row.isSymbolicLink())links.push(path);else if(row.isDirectory())walk(path);}};walk(made.root);
 expect(links.length).toBeGreaterThan(0);
 for(const link of links)expect(readlinkSync(link)).toBe(join(declaration.root,relative(made.root,link)));
 writeFileSync(join(made.root,".semio-mirror.json"),"{}\n");expect(mirrorIntactV1(workspace,made.root,[])).toBe(false);
 const healed=materializeClosedWorkspaceV1(workspace,directory);expect(readFileSync(join(healed.root,".semio-mirror.json"),"utf8")).toBe(mirrorDeclarationV1(workspace));
});

real("a mirror whose directory a sweep removed but whose completion marker stayed is built again, and Cargo itself loads its manifest",()=>{
 const root=fixture(),directory=join(root,"..",`swept-${process.pid}`);scratch.push(directory);
 const closure=manifestClosureV1(root,["crates/app"],{scope:"package",tests:"all"}),workspace=closedWorkspaceV1({root,workspace:root,closure});
 const first=materializeClosedWorkspaceV1(workspace,directory),marker=first.root+".complete";
 expect(mirrorIntactV1(workspace,first.root,[])).toBe(true);expect(existsSync(marker)).toBe(true);
 rmSync(first.root,{recursive:true,force:true});expect(existsSync(marker)).toBe(true);expect(mirrorIntactV1(workspace,first.root,[])).toBe(false);
 const again=materializeClosedWorkspaceV1(workspace,directory);
 expect(again.manifest).toBe(first.manifest);expect(existsSync(again.manifest)).toBe(true);expect(mirrorIntactV1(workspace,again.root,[])).toBe(true);
 const old=new Date(Date.now()-7200000);utimesSync(again.root,old,old);utimesSync(marker,old,old);utimesSync(join(again.root,".semio-mirror.json"),old,old);mkdirSync(join(again.root,".semio-holders","2147483646.lock"));materializeClosedWorkspaceV1(workspace,directory);expect(Date.now()-statSync(join(again.root,".semio-mirror.json")).mtimeMs).toBeLessThan(600000);expect([mirrorHeldV1(again.root),readdirSync(join(again.root,".semio-holders"))]).toEqual([true,[process.pid+".lock"]]);expect(Date.now()-statSync(again.root).mtimeMs).toBeLessThan(600000);expect(Date.now()-statSync(marker).mtimeMs).toBeLessThan(600000);
 const loaded=metadata(join(again.root,"crates/app/Cargo.toml"),root);expect(loaded.status,loaded.stderr).toBe(0);
 rmSync(join(again.root,"crates"),{force:true});expect(mirrorIntactV1(workspace,again.root,[])).toBe(false);
 const healed=materializeClosedWorkspaceV1(workspace,directory),loadedAgain=metadata(join(healed.root,"crates/app/Cargo.toml"),root);expect(loadedAgain.status,loadedAgain.stderr).toBe(0);
});

