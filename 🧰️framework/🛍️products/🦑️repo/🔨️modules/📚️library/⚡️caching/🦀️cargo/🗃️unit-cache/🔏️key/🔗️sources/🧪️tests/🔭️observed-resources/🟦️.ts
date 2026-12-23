import{afterAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join,relative,resolve}from"node:path";
import{fileURLToPath}from"node:url";
import{observesCompilerResourcesV1}from"../../🟦️.ts";
import fixture from"./🔣️.json"with{type:"json"};

/** 🔭️ A unit whose compiler reads the resource root writes observations only its own compile in its own lane can witness: it is compiled there every time, never stored or taken from elsewhere, so the build provenance reads them and Cargo never sees the value of another machine. */
const python=Bun.which("python3")??Bun.which("python"),scratch:string[]=[];
const directory=()=>{const path=realpathSync(mkdtempSync(join(tmpdir(),"observed-")));scratch.push(path);return path;};

test("a dependency file that tracks the resource root marks its unit, and Python reads the same",()=>{
 expect(python,"an independent Python is required").toBeTruthy();
 const out=spawnSync(python!,["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json"),join(import.meta.dir,"../../../../🧬️schema/🔣️.json")],{encoding:"utf8"});
 expect(out.status,out.stderr).toBe(0);
 expect(fixture.cases.map(row=>observesCompilerResourcesV1(row.depInfo))).toEqual(fixture.cases.map(row=>row.observes));
 expect(JSON.parse(out.stdout)).toEqual(fixture.cases.map(row=>row.observes));
});

test("through the wrapper with a real compiler: such a unit is compiled every time and keeps what it tracked, a unit beside it is served from the cache",()=>{
 const root=directory(),cache=join(root,"cache"),script=resolve(fileURLToPath(new URL(".",import.meta.url)),"../../../../📜️script.ts");
 mkdirSync(join(root,"src"),{recursive:true});
 writeFileSync(join(root,"src","observing.rs"),'pub const R:Option<&str>=option_env!("SEMIO_COMPILER_RESOURCE_ROOT");\n');
 writeFileSync(join(root,"src","plain.rs"),"pub fn one()->u32{1}\n");
 const run=(name:string)=>{const out=join(root,"out-"+name);rmSync(out,{recursive:true,force:true});mkdirSync(out,{recursive:true});const result=spawnSync(process.execPath,[script,"rustc","--crate-name",name,"--edition=2021",join(root,"src",name+".rs"),"--error-format=json","--json=artifacts,future-incompat","--crate-type","lib","--emit=dep-info,metadata,link","--out-dir",out,"-C","metadata=a","-C","extra-filename=-a"],{cwd:root,encoding:"utf8",env:{...process.env,RUSTUP_TOOLCHAIN:process.env.RUSTUP_TOOLCHAIN??"nightly-2026-07-20",SEMIO_COMPILER_RESOURCE_ROOT:join(root,"resources"),SEMIO_UNIT_CACHE_ROOT:cache,SEMIO_UNIT_CACHE_LANE:"l1",SEMIO_UNIT_CACHE_LANE_ROOT:join(cache,"l","l1"),SEMIO_UNIT_CACHE_TOOLCHAIN:"t",SEMIO_UNIT_CACHE_INNER:JSON.stringify(["rustc"]),SEMIO_CAS_ROOT:join(root,"cas"),CARGO_MANIFEST_DIR:join(root,"src"),CARGO_PKG_NAME:name}});expect(result.status,result.stderr).toBe(0);const rows=readFileSync(join(cache,"x","l1.jsonl"),"utf8").split("\n").filter(Boolean).map(line=>JSON.parse(line) as {kind:string;crate:string});return{kind:rows.filter(row=>row.crate===name&&(row.kind==="miss"||row.kind==="hit")).at(-1)!.kind,depInfo:join(out,name+"-a.d")};};
 expect([run("plain").kind,run("plain").kind]).toEqual(["miss","hit"]);
 const first=run("observing"),again=run("observing");
 expect([first.kind,again.kind]).toEqual(["miss","miss"]);
 expect(existsSync(again.depInfo)).toBe(true);
 expect(readFileSync(again.depInfo,"utf8")).toContain("# env-dep:SEMIO_COMPILER_RESOURCE_ROOT="+join(root,"resources"));
},180000);

for(const spelling of["relative","absolute"]as const)test("a real proc-macro read compiled through the wrapper from a "+spelling+" source records the real source paths, never the virtual workspace of the remap",()=>{
 const scriptDirectory=resolve(import.meta.dir,"../../../.."),workspace=realpathSync(resolve(import.meta.dir,"../".repeat(import.meta.dir.slice(import.meta.dir.indexOf("🧰️framework")).split(/[\\/]/u).length))),root=directory(),cache=join(root,"cache"),out=join(root,"out"),resources=join(root,"resources"),script=join(scriptDirectory,"📜️script.ts");
 mkdirSync(out,{recursive:true});
 const process_="🧰️framework/🔨️modules",recorder=process_+"/🏃️process/📦️artifacts/🏗️native-build/📥️resources/🧮️compiler/🦀️.rs",hash=process_+"/🔏️hash/🦀️.rs",fixtures=relative(workspace,import.meta.dir).replaceAll("\\","/"),macro=fixtures+"/🧫️macro/🦀️.rs",caller=fixtures+"/🧫️caller/🦀️.rs",manifest=join(workspace,fixtures,"🧫️caller");
 const spelled=(source:string)=>spelling==="absolute"?join(workspace,source):source;
 const compile=(name:string,source:string,type:string,extra:readonly string[],environment:Record<string,string>={})=>{const result=spawnSync(process.execPath,[script,"rustc","--crate-name",name,"--edition=2021",spelled(source),"--error-format=json","--json=artifacts,future-incompat","--crate-type",type,"--emit=dep-info,metadata,link","--remap-path-scope=object","--out-dir",out,"-C","metadata=a","-C","extra-filename=-a","-L","dependency="+out,...extra],{cwd:workspace,encoding:"utf8",env:{...process.env,RUSTUP_TOOLCHAIN:process.env.RUSTUP_TOOLCHAIN??"nightly-2026-07-20",SEMIO_OFFLOAD:"never",SEMIO_UNIT_CACHE_ROOT:cache,SEMIO_UNIT_CACHE_LANE:"l1",SEMIO_UNIT_CACHE_LANE_ROOT:join(cache,"l","l1"),SEMIO_UNIT_CACHE_TOOLCHAIN:"t",SEMIO_UNIT_CACHE_INNER:JSON.stringify(["rustc"]),SEMIO_CAS_ROOT:join(root,"cas"),CARGO_MANIFEST_DIR:manifest,CARGO_PKG_NAME:name,CARGO_CRATE_NAME:name,...environment}});expect(result.status,result.stderr).toBe(0);};
 const rlib=(name:string)=>name+"="+join(out,"lib"+name+"-a.rlib");
 compile("semio_framework_hash",hash,"lib",[]);
 compile("semio_framework_native_build_compiler_resources",recorder,"lib",["--extern",rlib("semio_framework_hash")]);
 compile("observed_macro",macro,"proc-macro",["--extern","proc_macro","--extern",rlib("semio_framework_native_build_compiler_resources"),"-C","prefer-dynamic"]);
 const library=readdirSync(out).find(name=>/^(lib)?observed_macro-a\.(dylib|so|dll)$/u.test(name))!;
 compile("observed_caller",caller,"lib",["--extern","observed_macro="+join(out,library)],{SEMIO_COMPILER_RESOURCE_ROOT:resources});
 const captures=readdirSync(resources);expect(captures).toHaveLength(1);
 const capture=JSON.parse(readFileSync(join(resources,captures[0]!,"observation.json"),"utf8"));
 const real=(source:string)=>join(workspace,source);
 expect(capture.completed).toBe(true);
 expect(capture.producer).toEqual({manifest:real(fixtures+"/🧫️macro/Cargo.toml"),source:real(macro)});
 expect(capture.caller).toEqual({manifest:join(manifest,"Cargo.toml"),crate:"observed_caller",source:real(caller)});
 expect(capture.resources.map((row:any)=>[row.path,row.callsite.source,row.operation.source])).toEqual([[join(manifest,"resource.txt"),real(macro),real(recorder)]]);
},600000);

afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
