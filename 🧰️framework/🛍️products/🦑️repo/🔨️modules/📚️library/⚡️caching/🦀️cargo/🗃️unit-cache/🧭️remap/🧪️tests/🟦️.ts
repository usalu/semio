import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import vectors from "./🔣️.json" with {type:"json"};
import {appleLinkV1,canonicalOutDirectoryArgumentsV1,canonicalSourceArgumentsV1,canonicalWorkspaceArgumentsV1,debugMapArgumentsV1,installNameArgumentsV1,linkRootArgumentsV1,machineNeutralRemapV1,objectRootArgumentsV1,remappedNameV1,remapsOfV1,rustSourceRemapArgumentsV1} from "../🟦️.ts";
import {rustCommitV1} from "../../🔏️key/🟦️.ts";

const fromSpec=(specs:readonly string[])=>remapsOfV1(specs.map(spec=>"--remap-path-prefix="+spec));
test("every vector gives the recorded name (TypeScript model)",()=>{for(const row of vectors.cases)expect(remappedNameV1(fromSpec(row.remaps),row.path),row.label).toBe(row.name);});
test("an independent Python model gives the same names as the vectors and the TypeScript model",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const rows=run.stdout.trim().split("\n").map(line=>JSON.parse(line) as {label:string;name:string});
 expect(rows.length).toBe(vectors.cases.length);
 rows.forEach((row,index)=>{expect(row.name,row.label).toBe(vectors.cases[index]!.name);});
});
test("both spellings of the flag and a path with equals signs",()=>{
 expect(remapsOfV1(["--remap-path-prefix","/a=b","--remap-path-prefix=/c=d=e","--other"])).toEqual([{from:"/a",to:"b"},{from:"/c=d",to:"e"}]);
});
test("the machine roots of a remapping are replaced by their role, everything else is kept",()=>{
 expect(machineNeutralRemapV1("--remap-path-prefix=/Users/a/.cargo/registry/src=")).toBe("--remap-path-prefix=⟨cargo-registry-src⟩=");
 expect(machineNeutralRemapV1("--remap-path-prefix=/home/b/c/registry/src=")).toBe("--remap-path-prefix=⟨cargo-registry-src⟩=");
 expect(machineNeutralRemapV1("--remap-path-prefix=/x/.cargo/git/checkouts=")).toBe("--remap-path-prefix=⟨cargo-git-checkouts⟩=");
 for(const from of["/tmp/r16-odd-target","/Users/a/lane/t-ce555540","C:\\work\\target"])expect(machineNeutralRemapV1("--remap-path-prefix="+from+"=/cargo/build-dir")).toBe("--remap-path-prefix=⟨cargo-build-dir⟩=/cargo/build-dir");
 expect(machineNeutralRemapV1("--remap-path-prefix=/work=/cargo/other")).toBe("--remap-path-prefix=/work=/cargo/other");
 expect(machineNeutralRemapV1("--remap-path-prefix=/u/.rustup/toolchains/t/lib/rustlib/src/rust=/rustc/abc")).toBe("--remap-path-prefix=⟨rust-src⟩=/rustc/abc");
 expect(machineNeutralRemapV1("--remap-path-prefix=/w=.")).toBe("--remap-path-prefix=/w=.");
 expect(machineNeutralRemapV1("--edition=2021")).toBe("--edition=2021");
});
test("the compiler itself records the names the model predicts (oracle: rustc)",()=>{
 const base=realpathSync(mkdtempSync(join(realpathSync(tmpdir()),"remap-oracle-")));
 try{
  for(const [index,row] of vectors.cases.entries()){
   const remaps=row.remaps.map(spec=>{const cut=spec.lastIndexOf("=");const from=spec.slice(0,cut);return from.startsWith("/")?join(base,from)+spec.slice(cut):spec;});
   const root=join(base,String(index));mkdirSync(join(root,row.path.startsWith("/")?row.path.split("/").slice(0,-1).join("/"):"."),{recursive:true});
   const full=join(root,row.path);mkdirSync(join(full,".."),{recursive:true});writeFileSync(full,"pub const N:&str=file!();\n");
   const rooted=row.remaps.map(spec=>{const cut=spec.lastIndexOf("=");return"--remap-path-prefix="+root+spec.slice(0,cut)+spec.slice(cut);});
   const result=spawnSync("rustc",["--edition=2021","--crate-type","lib","--emit=metadata","--remap-path-scope=all",...rooted,"-o",join(root,"o.rmeta"),full],{encoding:"utf8",env:{...process.env,RUSTUP_TOOLCHAIN:"nightly-2026-07-20"}});
   if(result.status!==0)continue;
   const strings=spawnSync("strings",["-a",join(root,"o.rmeta")],{encoding:"utf8"}).stdout;
   const expected=remappedNameV1(fromSpec(row.remaps.map(spec=>{const cut=spec.lastIndexOf("=");return root+spec.slice(0,cut)+spec.slice(cut);})),full);
   if(expected!==""&&!/^\/(?:private\/)?var/.test(expected))expect(strings.includes(expected),`${row.label}: ${expected}`).toBe(true);
  }
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("Apple's linker options are given to Mach-O links only: never to a wasm component, always to host units and macOS targets",()=>{
 const wasm=["--crate-name","plug","--crate-type","cdylib","--target","wasm32-wasip2"],host=["--crate-name","plug","--crate-type","proc-macro"],native=["--crate-type","bin","--target","aarch64-apple-darwin"],other=["--crate-type","cdylib","--target","x86_64-unknown-linux-gnu"];
 expect([appleLinkV1(wasm),appleLinkV1(host),appleLinkV1(native),appleLinkV1(other),appleLinkV1(["--target=wasm32-unknown-unknown"])]).toEqual([false,true,true,false,false]);
 expect(linkRootArgumentsV1(wasm,"/out","darwin")).toEqual([]);expect(linkRootArgumentsV1(other,"/out","darwin")).toEqual([]);
 expect(objectRootArgumentsV1(native,"/out/","darwin")).toEqual(["-Clink-arg=-Wl,-oso_prefix,/out/"]);expect(objectRootArgumentsV1(["--crate-type","cdylib"],"/out","darwin")).toEqual(["-Clink-arg=-Wl,-oso_prefix,/out/"]);
 expect(installNameArgumentsV1(host,"darwin")).toEqual(["-Clink-arg=-Wl,-install_name,@rpath/libplug.dylib"]);
 for(const type of ["cdylib","dylib"])expect(installNameArgumentsV1(["--crate-name","plug","--crate-type",type,"-C","extra-filename=-ab12"],"darwin"),type).toEqual(["-Clink-arg=-Wl,-install_name,@rpath/libplug-ab12.dylib"]);
 for(const type of ["bin","staticlib","lib"])expect(installNameArgumentsV1(["--crate-name","plug","--crate-type",type],"darwin"),type).toEqual([]);expect(installNameArgumentsV1([...host,"--target","wasm32-wasip2"],"darwin")).toEqual([]);
 expect(linkRootArgumentsV1(native,"/out","linux")).toEqual([]);
});

test("the standard library source is remapped for every unit: the rule is stated once, a remap that exists is not repeated, and the compiler itself records no sysroot path with the flag (oracle: rustc)",()=>{
 const sysroot="/Users/a/.rustup/toolchains/t",commit="9f36de775bc636c8e88c31a173c2bcb6995956a0",from=sysroot+"/lib/rustlib/src/rust";
 expect(rustSourceRemapArgumentsV1(["--crate-name","x"],sysroot,commit)).toEqual([`--remap-path-prefix=${from}=/rustc/${commit}`]);
 expect(rustSourceRemapArgumentsV1(["--remap-path-prefix="+from+"=/rustc/"+commit],sysroot+"/",commit)).toEqual([]);
 expect(rustSourceRemapArgumentsV1([],undefined,commit)).toEqual([]);expect(rustSourceRemapArgumentsV1([],sysroot,undefined)).toEqual([]);
 expect(machineNeutralRemapV1(rustSourceRemapArgumentsV1([],sysroot,commit)[0]!)).toBe(`--remap-path-prefix=⟨rust-src⟩=/rustc/${commit}`);
 const environment={...process.env,RUSTUP_TOOLCHAIN:"nightly-2026-07-20"},probe=spawnSync("rustc",["--print","sysroot"],{encoding:"utf8",env:environment}),real=probe.stdout.trim(),hash=/^commit-hash: ([0-9a-f]{40})$/mu.exec(spawnSync("rustc",["-vV"],{encoding:"utf8",env:environment}).stdout)?.[1];
 if(probe.status!==0||hash===undefined||!existsSync(join(real,"lib","rustlib","src","rust","library")))return;
 const base=realpathSync(mkdtempSync(join(realpathSync(tmpdir()),"rust-src-")));
 try{
  writeFileSync(join(base,"l.rs"),"pub fn f(x:u32)->u32{ x.wrapping_pow(3).rotate_left(5).saturating_add(x.pow(2)) }\npub fn g(v:&[u32])->u32{ v.iter().map(|x|x.wrapping_mul(3)).sum() }\n");
  const build=(extra:readonly string[],out:string,scope:readonly string[]=["--remap-path-scope=all"])=>{mkdirSync(join(base,out));const run=spawnSync("rustc",["--crate-name","l","--edition=2021","l.rs","--crate-type","lib","--emit=link","-C","debuginfo=2","-C","opt-level=1","-C","metadata=a","-C","extra-filename=-a",...scope,`--remap-path-prefix=${base}=.`,...extra,"--out-dir",out],{cwd:base,encoding:"utf8",env:environment});expect(run.status,run.stderr).toBe(0);return readFileSync(join(base,out,"libl-a.rlib"));};
  const plain=build([],"plain"),mapped=build(rustSourceRemapArgumentsV1([],real,hash),"mapped");
  expect(plain.includes(Buffer.from(real)),"without the flag the sysroot path is in the unit").toBe(true);expect(mapped.includes(Buffer.from(real)),"with the flag no path of the machine is left").toBe(false);
  const bare=build([],"bare-plain",[]),bareMapped=build(rustSourceRemapArgumentsV1([],real,hash),"bare-mapped",[]);
  expect(bare.includes(Buffer.from(real)),"a command line without a remap scope (a profile without trim-paths) holds the sysroot path as well").toBe(true);expect(bareMapped.includes(Buffer.from(real)),"and the flag removes it there too, so the wrapper adds it whether or not Cargo gave a scope").toBe(false);
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("the commit the standard library remap names is the compiler's own, also when the launcher states the toolchain by its channel name (oracle: rustc)",()=>{
 const environment={...process.env,RUSTUP_TOOLCHAIN:"nightly-2026-07-20",SEMIO_UNIT_CACHE_TOOLCHAIN:undefined},expected=/^commit-hash: ([0-9a-f]{40})$/mu.exec(spawnSync("rustc",["-vV"],{encoding:"utf8",env:environment}).stdout??"")?.[1];
 if(expected===undefined)return;
 const root=mkdtempSync(join(tmpdir(),"rust-commit-"));
 try{
  for(const stated of[undefined,"nightly-2026-07-20"])expect(rustCommitV1(root,["rustc"],{...environment,SEMIO_UNIT_CACHE_TOOLCHAIN:stated}),String(stated)).toBe(expected);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("one source file spelled with and without `..` segments compiles to the same bytes after canonicalisation (oracle: rustc)",()=>{
 const base=realpathSync(mkdtempSync(join(realpathSync(tmpdir()),"remap-spelling-")));
 try{
  mkdirSync(join(base,"module","packages","rust"),{recursive:true});writeFileSync(join(base,"module","lib.rs"),"pub fn f<T:Clone>(x:&T)->T{x.clone()}\npub const N:&str=file!();\n");
  const spelled="module/packages/rust/../../lib.rs",plain="module/lib.rs";
  const compile=(source:string,out:string):Buffer[]=>{
   mkdirSync(join(base,out),{recursive:true});
   const args=["--edition=2021","--crate-type","lib","--crate-name","spell","--emit=metadata,link","-Cmetadata=x","-Cextra-filename=-x","--remap-path-prefix="+base+"=.","--out-dir",out,source];
   const result=spawnSync("rustc",canonicalSourceArgumentsV1(args,source,base) as string[],{encoding:"utf8",cwd:base,env:{...process.env,RUSTC_BOOTSTRAP:"1"}});
   expect(result.status,result.stderr).toBe(0);
   return[readFileSync(join(base,out,"libspell-x.rlib")),readFileSync(join(base,out,"libspell-x.rmeta"))];
  };
  const raw=(source:string,out:string):Buffer[]=>{
   mkdirSync(join(base,out),{recursive:true});
   const result=spawnSync("rustc",["--edition=2021","--crate-type","lib","--crate-name","spell","--emit=metadata,link","-Cmetadata=x","-Cextra-filename=-x","--remap-path-prefix="+base+"=.","--out-dir",out,source],{encoding:"utf8",cwd:base,env:{...process.env,RUSTC_BOOTSTRAP:"1"}});
   expect(result.status,result.stderr).toBe(0);
   return[readFileSync(join(base,out,"libspell-x.rlib")),readFileSync(join(base,out,"libspell-x.rmeta"))];
  };
  const [rawSpelled,rawPlain]=[raw(spelled,"r1"),raw(plain,"r2")];
  expect(rawSpelled[0]!.equals(rawPlain[0]!),"control: the spelling alone changes the rlib").toBe(false);
  const [canonSpelled,canonPlain]=[compile(spelled,"c1"),compile(plain,"c2")];
  expect(canonSpelled[0]!.equals(canonPlain[0]!)).toBe(true);expect(canonSpelled[1]!.equals(canonPlain[1]!)).toBe(true);
 }finally{rmSync(base,{recursive:true,force:true});}
});
test("canonicalisation rewrites only a relative source whose normal form is the same file",()=>{
 const base=realpathSync(mkdtempSync(join(realpathSync(tmpdir()),"remap-spelling-")));
 try{
  mkdirSync(join(base,"a","b"),{recursive:true});mkdirSync(join(base,"elsewhere","deep"),{recursive:true});
  writeFileSync(join(base,"a","x.rs"),"");writeFileSync(join(base,"x.rs"),"");writeFileSync(join(base,"elsewhere","x.rs"),"");symlinkSync(join(base,"elsewhere","deep"),join(base,"a","link"));
  const args=(source:string)=>["--crate-name","c",source,"--edition=2021"];
  expect(canonicalSourceArgumentsV1(args("a/b/../x.rs"),"a/b/../x.rs",base)).toEqual(args("a/x.rs"));
  expect(canonicalSourceArgumentsV1(args("./a/x.rs"),"./a/x.rs",base)).toEqual(args("a/x.rs"));
  expect(canonicalSourceArgumentsV1(args("a/x.rs"),"a/x.rs",base)).toEqual(args("a/x.rs"));
  expect(canonicalSourceArgumentsV1(args("a/link/../x.rs"),"a/link/../x.rs",base),"a link makes the lexical form another file").toEqual(args("a/link/../x.rs"));
  expect(canonicalSourceArgumentsV1(args(join(base,"a","b","..","x.rs")),join(base,"a","b","..","x.rs"),base)).toEqual(args(join(base,"a","b","..","x.rs")));
  expect(canonicalSourceArgumentsV1(args("missing/../x.rs"),"missing/../x.rs",base)).toEqual(args("missing/../x.rs"));
  expect(canonicalSourceArgumentsV1(args("a/x.rs"),"",base)).toEqual(args("a/x.rs"));
 }finally{rmSync(base,{recursive:true,force:true});}
});
test("the generated-source directory of a build script is named one way in every compile, in the crate and in its dependent (oracle: rustc)",()=>{
 const base=realpathSync(mkdtempSync(join(realpathSync(tmpdir()),"remap-out-")));
 try{
  mkdirSync(join(base,"src"),{recursive:true});
  writeFileSync(join(base,"src","d.rs"),'include!(concat!(env!("OUT_DIR"),"/gen.rs"));\npub trait T{fn t(&self)->u32;}\nimpl<X:Clone> T for X{fn t(&self)->u32{gen()}}\n');
  writeFileSync(join(base,"src","w.rs"),"extern crate d;\nuse d::T;\npub fn f()->u32{5u8.t()+String::new().t()}\n");
  const build=(hash:string,canonical:boolean):{d:Buffer;w:Buffer}=>{
   const outDir=join(base,"lane"+hash,"build","d",hash,"out"),out=join(base,"o"+hash+(canonical?"c":"r"));
   mkdirSync(outDir,{recursive:true});mkdirSync(out,{recursive:true});writeFileSync(join(outDir,"gen.rs"),"pub fn gen()->u32{1}\n");
   const given=["--edition=2021","--crate-type","lib","--crate-name","d","--emit=metadata","-Cmetadata=dm","-Cextra-filename=-dm","--remap-path-prefix="+join(base,"lane"+hash,"build")+"=/cargo/build-dir","--out-dir",out,"src/d.rs"],env={...process.env,OUT_DIR:outDir,RUSTC_BOOTSTRAP:"1"};
   const first=spawnSync("rustc",(canonical?canonicalOutDirectoryArgumentsV1(given,outDir):given) as string[],{encoding:"utf8",cwd:base,env});expect(first.status,first.stderr).toBe(0);
   const second=spawnSync("rustc",["--edition=2021","--crate-type","lib","--crate-name","w","--emit=metadata","-Cmetadata=wm","--extern","d="+join(out,"libd-dm.rmeta"),"--out-dir",out,"src/w.rs"],{encoding:"utf8",cwd:base,env});expect(second.status,second.stderr).toBe(0);
   return{d:readFileSync(join(out,"libd-dm.rmeta")),w:readFileSync(join(out,"libw.rmeta"))};
  };
  const [rawA,rawB]=[build("aaaa1111aaaa1111",false),build("bbbb2222bbbb2222",false)];
  expect(rawA.d.equals(rawB.d),"control: Cargo's hash directory alone changes the crate").toBe(false);expect(rawA.w.equals(rawB.w),"control: and its dependent").toBe(false);
  const [canonA,canonB]=[build("cccc3333cccc3333",true),build("dddd4444dddd4444",true)];
  expect(canonA.d.equals(canonB.d)).toBe(true);expect(canonA.w.equals(canonB.w)).toBe(true);
 }finally{rmSync(base,{recursive:true,force:true});}
});
test("the generated-source remapping is appended last, once, and only for an absolute OUT_DIR; the key sees it as a role",()=>{
 const args=["--crate-name","c","--remap-path-prefix=/b=/cargo/build-dir","x.rs"],out="/b/serde/0123456789abcdef/out";
 const once=canonicalOutDirectoryArgumentsV1(args,out);
 expect(once).toEqual([...args,"--remap-path-prefix="+out+"=/cargo/out-dir"]);
 expect(canonicalOutDirectoryArgumentsV1(once,out)).toEqual(once);
 expect(canonicalOutDirectoryArgumentsV1(args,undefined)).toEqual(args);expect(canonicalOutDirectoryArgumentsV1(args,"")).toEqual(args);expect(canonicalOutDirectoryArgumentsV1(args,"out")).toEqual(args);
 expect(canonicalOutDirectoryArgumentsV1(args,out+"/")).toEqual([...args,"--remap-path-prefix="+out+"=/cargo/out-dir"]);
 expect(remappedNameV1(remapsOfV1(once),out+"/private.rs")).toBe("/cargo/out-dir/private.rs");
 for(const from of["/b/x/1111111111111111/out","/Users/a/lane/build/y/2222222222222222/out"])expect(machineNeutralRemapV1("--remap-path-prefix="+from+"=/cargo/out-dir")).toBe("--remap-path-prefix=⟨cargo-out-dir⟩=/cargo/out-dir");
});

test("the workspace remapping is appended last, once, for every crate type of a compile and an absolute working directory; the key sees it as a role and every machine keys it alike",()=>{
 const macro=["--crate-name","m","--crate-type","proc-macro","--out-dir","o","--remap-path-prefix=/b=/cargo/build-dir","x.rs"];
 for(const cwd of ["/Users/a/semio","/home/b/semio/"]){
  const once=canonicalWorkspaceArgumentsV1(macro,cwd);
  expect(once).toEqual([...macro,"--remap-path-prefix="+cwd.replace(/\/+$/u,"")+"=/semio/workspace"]);
  expect(canonicalWorkspaceArgumentsV1(once,cwd),"idempotent").toEqual(once);
  expect(remappedNameV1(remapsOfV1(once),cwd.replace(/\/+$/u,"")+"/crate/lib.rs")).toBe("/semio/workspace/crate/lib.rs");
  expect(once.map(machineNeutralRemapV1).slice(-1)).toEqual(["--remap-path-prefix=⟨cargo-workspace⟩=/semio/workspace"]);
 }
 for(const type of ["bin","lib","rlib","staticlib","cdylib","dylib","proc-macro"])expect(canonicalWorkspaceArgumentsV1(["--crate-type="+type,"--out-dir","o","x.rs"],"/w"),type).toEqual(["--crate-type="+type,"--out-dir","o","x.rs","--remap-path-prefix=/w=/semio/workspace"]);
 for(const probe of [["-","--crate-name","___","--print=file-names","--crate-type","bin"],["-vV"],["--crate-type","bin","x.rs"],["--out-dir","o","x.rs"]])expect(canonicalWorkspaceArgumentsV1(probe,"/w"),probe.join(" ")).toEqual(probe);
 expect(canonicalWorkspaceArgumentsV1(macro,"w")).toEqual(macro);expect(canonicalWorkspaceArgumentsV1(macro,"")).toEqual(macro);
 const given=[...macro,"--remap-path-prefix=/w=/mine"];expect(canonicalWorkspaceArgumentsV1(given,"/w/")).toEqual(given);
});
test("a macOS link leaves out the debug map; any other target, platform, crate type or an explicit flag gets none",()=>{
 const macro=["--crate-type","proc-macro","--crate-name","m"];
 expect(debugMapArgumentsV1(macro,"darwin")).toEqual(["-Clink-arg=-Wl,-S"]);expect(debugMapArgumentsV1(["--crate-type","cdylib"],"darwin")).toEqual(["-Clink-arg=-Wl,-S"]);
 expect(debugMapArgumentsV1(macro,"linux")).toEqual([]);expect(debugMapArgumentsV1(macro,"win32")).toEqual([]);
 expect(debugMapArgumentsV1(["--crate-type","bin"],"darwin")).toEqual(["-Clink-arg=-Wl,-S"]);expect(debugMapArgumentsV1(["--crate-type","dylib"],"darwin")).toEqual(["-Clink-arg=-Wl,-S"]);
 for(const type of ["lib","rlib","staticlib"])expect(debugMapArgumentsV1(["--crate-type",type],"darwin"),type).toEqual([]);
 expect(debugMapArgumentsV1([...macro,"--target","wasm32-wasip2"],"darwin")).toEqual([]);
 expect(debugMapArgumentsV1([...macro,"-Clink-arg=-Wl,-S"],"darwin")).toEqual([]);
});
test("a proc-macro built in two checkouts has the same bytes and holds neither path once the workspace is remapped and the debug map left out (oracle: rustc and the bytes themselves)",()=>{
 const base=realpathSync(mkdtempSync(join(realpathSync(tmpdir()),"remap-ws-")));
 try{
  const build=(name:string,canonical:boolean):Buffer=>{
   const root=join(base,name);mkdirSync(join(root,"crate"),{recursive:true});mkdirSync(join(root,"out"),{recursive:true});
   writeFileSync(join(root,"crate","lib.rs"),"extern crate proc_macro;\nuse proc_macro::TokenStream;\n#[proc_macro]\npub fn m(_i:TokenStream)->TokenStream{\"1\".parse().unwrap()}\n");
   const given=["--edition=2021","--crate-type","proc-macro","--crate-name","m","-Cdebuginfo=2","-Cmetadata=a","--out-dir","out","crate/lib.rs"];
   const args=canonical?[...canonicalWorkspaceArgumentsV1(given,root),...debugMapArgumentsV1(given)]:given;
   const run=spawnSync("rustc",args as string[],{encoding:"utf8",cwd:root,env:{...process.env,RUSTC_BOOTSTRAP:"1"}});expect(run.status,run.stderr).toBe(0);
   const library=readdirSync(join(root,"out")).find(file=>/^libm\.(dylib|so)$|^m\.dll$/u.test(file))!;
   const bytes=readFileSync(join(root,"out",library));
   if(canonical)expect(bytes.includes(Buffer.from(root)),"no path of the checkout is left in the library").toBe(false);
   return bytes;
  };
  const [rawA,rawB]=[build("wsA",false),build("wsB",false)];
  expect(rawA.equals(rawB),"control: the checkout path alone changes the library").toBe(false);
  expect(build("wsC",true).equals(build("wsD",true)),"the same unit is the same library in two checkouts").toBe(true);
 }finally{rmSync(base,{recursive:true,force:true});}
});

const WORKSPACE_UNIT_KINDS=[
 {kind:"rlib with a dependency",type:"rlib",crate:"l",extern:"d",find:/^libl-.*\.rlib$/u},
 {kind:"binary",type:"bin",crate:"b",extern:"d",find:/^b-.*$/u},
 {kind:"build script",type:"bin",crate:"build_script_build",extern:undefined,find:/^build_script_build-.*$/u},
 {kind:"test binary",type:"bin",crate:"t",extern:"d",find:/^t-.*$/u,test:true},
 {kind:"cdylib",type:"cdylib",crate:"c",extern:"d",find:/^libc-.*\.(dylib|so)$|^c-.*\.dll$/u},
] as const;
test("a unit of every kind built in two checkouts at different depths has the same bytes and holds neither path once the workspace is remapped and the debug map left out (oracle: rustc and the bytes themselves)",()=>{
 const base=realpathSync(mkdtempSync(join(realpathSync(tmpdir()),"remap-kinds-")));
 try{
  const build=(row:typeof WORKSPACE_UNIT_KINDS[number],name:string,canonical:boolean):Buffer=>{
   const root=join(base,name);mkdirSync(join(root,"crate"),{recursive:true});mkdirSync(join(root,"out"),{recursive:true});
   writeFileSync(join(root,"crate","d.rs"),"pub fn d()->&'static str{file!()}\npub fn p(x:Option<u8>)->u8{x.unwrap()}\n");
   writeFileSync(join(root,"crate","l.rs"),"pub fn l()->&'static str{file!()}\npub fn q(x:Option<u8>)->u8{x.expect(\"q\")}\n");
   writeFileSync(join(root,"crate","b.rs"),"fn main(){println!(\"{}\",file!());let v:Option<u8>=std::env::args().nth(5).map(|_|1);println!(\"{}\",v.unwrap()+d::p(v));}\n");
   writeFileSync(join(root,"crate","t.rs"),"#[test]\nfn t(){assert_eq!(d::p(Some(1)),1);assert!(file!().ends_with(\"t.rs\"));}\n");
   writeFileSync(join(root,"crate","c.rs"),"#[no_mangle]\npub extern \"C\" fn c(x:u8)->u8{d::p(Some(x))}\n");
   writeFileSync(join(root,"crate","build_script_build.rs"),"fn main(){println!(\"{}\",file!());let v:Option<u8>=std::env::args().nth(5).map(|_|1);println!(\"{}\",v.unwrap());}\n");
   const environment={...process.env,RUSTC_BOOTSTRAP:"1"},compile=(args:readonly string[])=>{
    const withFlags=canonical?[...canonicalWorkspaceArgumentsV1(args,root),...debugMapArgumentsV1(args),...objectRootArgumentsV1(args,join(root,"out"))]:args,run=spawnSync("rustc",withFlags as string[],{encoding:"utf8",cwd:root,env:environment});expect(run.status,run.stderr).toBe(0);
   };
   const common=["--edition=2021","-Cdebuginfo=2","--out-dir","out","-Ldependency=out"];
   compile([...common,"--crate-type","rlib","--crate-name","d","-Cmetadata=d","-Cextra-filename=-d","crate/d.rs"]);
   const source=row.crate==="l"?"crate/l.rs":row.crate==="b"?"crate/b.rs":row.crate==="t"?"crate/t.rs":row.crate==="c"?"crate/c.rs":"crate/build_script_build.rs";
   compile([...common,"--crate-type",row.type,"--crate-name",row.crate,"-Cmetadata=x","-Cextra-filename=-x",...row.extern?["--extern","d="+join(root,"out","libd-d.rlib")]:[],...("test" in row)?["--test"]:[],source]);
   const file=readdirSync(join(root,"out")).find(entry=>row.find.test(entry)&&!entry.endsWith(".dSYM")&&!entry.endsWith(".d"))!;
   expect(file,row.kind).toBeDefined();
   const bytes=readFileSync(join(root,"out",file));
   if(canonical)expect(bytes.includes(Buffer.from(root)),`${row.kind}: no path of the checkout is left`).toBe(false);
   return bytes;
  };
  for(const row of WORKSPACE_UNIT_KINDS){
   const [rawA,rawB]=[build(row,row.kind.replaceAll(" ","")+"-a",false),build(row,"x/"+row.kind.replaceAll(" ","")+"-bb/deeper",false)];
   expect(rawA.equals(rawB),`${row.kind}: control, the checkout path alone changes the unit`).toBe(false);
   expect(build(row,row.kind.replaceAll(" ","")+"-c",true).equals(build(row,"y/z/"+row.kind.replaceAll(" ","")+"-dd",true)),`${row.kind}: the same unit is the same bytes in two checkouts`).toBe(true);
  }
 }finally{rmSync(base,{recursive:true,force:true});}
});
test("a crate that bakes `env!(\"CARGO_MANIFEST_DIR\")` into its code keeps the manifest path although the workspace is remapped: the compiler reads the variable before any remapping, so the unit stays keyed on the root `manifest` (oracle: rustc)",()=>{
 const base=realpathSync(mkdtempSync(join(realpathSync(tmpdir()),"remap-manifest-")));
 try{
  const build=(name:string):Buffer=>{
   const root=join(base,name);mkdirSync(join(root,"crate"),{recursive:true});mkdirSync(join(root,"out"),{recursive:true});
   writeFileSync(join(root,"crate","m.rs"),"pub const M:&str=env!(\"CARGO_MANIFEST_DIR\");\n");
   const args=["--edition=2021","-Cdebuginfo=2","--out-dir","out","--crate-type","rlib","--crate-name","m","-Cmetadata=m","-Cextra-filename=-m","crate/m.rs"],run=spawnSync("rustc",[...canonicalWorkspaceArgumentsV1(args,root)] as string[],{encoding:"utf8",cwd:root,env:{...process.env,RUSTC_BOOTSTRAP:"1",CARGO_MANIFEST_DIR:join(root,"crate")}});expect(run.status,run.stderr).toBe(0);
   return readFileSync(join(root,"out","libm-m.rlib"));
  };
  const [first,second]=[build("one"),build("two/deeper")];
  expect(first.includes(Buffer.from(join(base,"one","crate")))).toBe(true);expect(first.equals(second)).toBe(false);
 }finally{rmSync(base,{recursive:true,force:true});}
});
