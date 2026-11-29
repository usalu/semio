import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {copyFileSync,existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {createHash} from "node:crypto";
import vectors from "./🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {INTERFACE_POLICY_V1,archiveSymbolsV1,canaryDueV1,canaryFaultV1,disableInterfaceV1,interfaceDisabledV1,normalizedOutputDigestV1,exportsDigestV1,unitExportsV1,currentHashV1,dependenciesFileV1,identityFileV1,interfaceDigestV1,interfaceEligibilityV1,interfaceIdentityV1,lexRustV1,maskRustSourceV1,parseListRootV1,rebaseMetadataV1,rebaseRestoredUnitV1,restoredClosureViolationV1,dependencyLibrariesV1,settleUnitInterfaceV1,svhBytesV1,writeDependenciesV1,writeIdentitiesV1} from "../🟦️.ts";
import {parseRustcUnitV1} from "../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🟦️.ts";

/** 🧣️ Interface laws: a body-only edit leaves the interface digest of the source alone exactly where no dependant can observe the body, the Python model and the compiler itself agree, and a dependant compiled against the old library, rebased onto the new one, behaves like a dependant compiled against the new one. */
const here=fileURLToPath(new URL(".",import.meta.url)),policy=INTERFACE_POLICY_V1,sha=(value:string|Uint8Array)=>createHash("sha256").update(value).digest("hex");
const scratch:string[]=[];
const directory=(label:string)=>{const path=realpathSync(mkdtempSync(join(tmpdir(),"r39-"+label+"-")));scratch.push(path);return path;};
afterAll(()=>{if(!process.env.SEMIO_TEST_KEEP)for(const path of scratch)rmSync(path,{recursive:true,force:true});});

function findRustc():string[]|undefined{
 if(process.env.SEMIO_TEST_RUSTC)return[process.env.SEMIO_TEST_RUSTC];
 const roots=[process.env.SEMIO_TEST_CHECKOUT,"/Users/ueli/Documents/semio",resolve(here,"../../../../../../../../../..")].filter((root):root is string=>root!==undefined);
 for(const root of roots){
  try{
   const channel=/^channel\s*=\s*"([^"]+)"/mu.exec(readFileSync(join(root,"rust-toolchain.toml"),"utf8"))?.[1];if(channel===undefined)continue;
   const directoryOf=join(process.env.RUSTUP_HOME??join(homedir(),".rustup"),"toolchains");
   const name=readdirSync(directoryOf).find(entry=>entry.startsWith(channel+"-"));
   if(name!==undefined&&existsSync(join(directoryOf,name,"bin","rustc")))return[join(directoryOf,name,"bin","rustc")];
  }catch{}
 }
 return undefined;
}
const rustc=findRustc(),real=rustc===undefined?test.skip:test;
const environment={...process.env,RUSTC_BOOTSTRAP:"1"} as Record<string,string|undefined>;

const analysis=(text:string)=>maskRustSourceV1(text);
const digestOf=(text:string)=>interfaceDigestV1([{name:"lib.rs",bytes:Buffer.from(text)}]).digest;

test("the policy is a closed constant of the schema",()=>{
 expect(schema.definitions.Policy.const).toEqual(policy);
 expect(Object.keys(policy).sort()).toEqual(["canary","exports","namespace","rebase","sidecars","source","unit","version"]);
});

test("every vector gives equal interface digests exactly where it says (TypeScript model)",()=>{
 for(const row of vectors.cases)expect(digestOf(row.old)===digestOf(row.new),row.label).toBe(row.equal);
});

test("an independent Python model gives the same equality, the same number of masked bodies and the same masked text",()=>{
 const run=spawnSync("python3",["-I",join(here,"🐍️.py"),join(here,"🔣️.json"),join(here,"../🧬️schema/🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const rows=run.stdout.trim().split("\n").map(line=>JSON.parse(line) as {label:string;equal:boolean;oldBodies:number;newBodies:number;oldMasked:string});
 expect(rows.length).toBe(vectors.cases.length);
 rows.forEach((row,index)=>{
  const vector=vectors.cases[index]!,old=analysis(vector.old),next=analysis(vector.new);
  expect(row.equal,vector.label).toBe(vector.equal);
  expect(row.oldBodies,vector.label).toBe(old.bodies);expect(row.newBodies,vector.label).toBe(next.bodies);
  expect(row.oldMasked,vector.label).toBe(old.masked);
 });
});

test("the lexer reads literals, lifetimes, nested comments and raw identifiers, and refuses unfinished ones",()=>{
 const kinds=(text:string)=>(lexRustV1(text)??[]).map(token=>token.kind+":"+token.text);
 expect(kinds("'a 'b' '\\n' r#\"x\"y\"# b'z' br\"q\" c\"s\" r#type /* a /* b */ c */ x // y")).toEqual(["lt:'a","chr:'b'","chr:'\\n'","str:r#\"x\"y\"#","chr:b'z'","str:br\"q\"","str:c\"s\"","id:r#type","id:x"]);
 expect(lexRustV1("fn f() { \"open")).toBeUndefined();
 expect(lexRustV1("/* open")).toBeUndefined();
 expect(kinds("1.5e3 1..2 0xFF_u8")).toEqual(["num:1.5e3","num:1","p:.","p:.","num:2","num:0xFF_u8"]);
});

test("a masked body is replaced by the placeholder and nothing else changes",()=>{
 const text="/// doc\npub fn f(x: u32) -> u32 { x + 1 }\npub const K: u32 = 2;\n",result=analysis(text);
 expect(result.masked).toBe("/// doc\npub fn f(x: u32) -> u32 "+policy.source.maskedBody+"\npub const K: u32 = 2;\n");
 expect(result.bodies).toBe(1);expect(result.void).toBe(false);
 expect(analysis("pub fn f() {").void,"unbalanced brackets cannot be read").toBe(true);
 expect(analysis("pub fn f() { x }\n").masked.length).toBeLessThan("pub fn f() { x }\n".length+policy.source.maskedBody.length);
});

test("a set of files: other files count by bytes, one unreadable file or one include! puts every Rust file back to bytes",()=>{
 const rust=(text:string)=>({name:"a.rs",bytes:Buffer.from(text)}),other=(text:string)=>({name:"Cargo.toml",bytes:Buffer.from(text)});
 const one="pub fn f() { 1 }\n",two="pub fn f() { 2 }\n";
 expect(interfaceDigestV1([rust(one),other("x")]).digest).toBe(interfaceDigestV1([rust(two),other("x")]).digest);
 expect(interfaceDigestV1([rust(one),other("x")]).digest).not.toBe(interfaceDigestV1([rust(one),other("y")]).digest);
 expect(interfaceDigestV1([rust(one),{name:"b.rs",bytes:Buffer.from("include!(\"c.rs\");")}]).digest).not.toBe(interfaceDigestV1([rust(two),{name:"b.rs",bytes:Buffer.from("include!(\"c.rs\");")}]).digest);
 expect(interfaceDigestV1([rust(one),{name:"b.rs",bytes:Buffer.from("fn g( {")}]).digest).not.toBe(interfaceDigestV1([rust(two),{name:"b.rs",bytes:Buffer.from("fn g( {")}]).digest);
 expect(interfaceDigestV1([{name:"a.rs",bytes:null}]).digest).not.toBe(interfaceDigestV1([{name:"a.rs",bytes:Buffer.from("")}]).digest);
 expect(interfaceDigestV1([rust(one),other("x")]).digest,"the order of the files does not matter").toBe(interfaceDigestV1([other("x"),rust(one)]).digest);
 expect(interfaceDigestV1([rust(one),rust(two)]).bodies).toBe(2);
});

test("a unit qualifies only as a plain, unoptimised library command line",()=>{
 const check=(extra:readonly string[],base:readonly string[]=["--crate-name","a","--edition=2021","src/lib.rs","--crate-type","lib","--emit=dep-info,metadata","-C","metadata=x","-Z","threads=0"])=>{const args=[...base,...extra];return interfaceEligibilityV1(parseRustcUnitV1(args),args);};
 expect(check([])).toBeUndefined();
 expect(check(["-C","opt-level=0"])).toBeUndefined();
 expect(check(["-C","opt-level=3"])).toBe("optimised");
 expect(check(["-Copt-level=s"])).toBe("optimised");
 expect(check(["-O"])).toBe("optimised");
 expect(check(["--test"])).toBe("test-harness");
 expect(check(["-Z","inline-mir"])).toBe("unstable:inline-mir");
 expect(check(["-Zcross-crate-inline-threshold=always"])).toBe("unstable:cross-crate-inline-threshold");
 expect(check([],["--crate-name","a","src/lib.rs","--crate-type","bin","--emit=dep-info,metadata"])).toBe("crate-type");
 expect(check([],["--crate-name","a","src/lib.rs","--crate-type","proc-macro","--emit=dep-info,metadata"])).toBe("crate-type");
 expect(check([],["--crate-name","a","src/lib.rs","--crate-type","lib","--emit=dep-info,link"])).toBe("no-metadata");
 expect(check([],["--crate-name","a","src/lib.rs","--crate-type","lib","--emit=dep-info,metadata,link"]),"a code unit is linked to and does not qualify before the key is wired to the exports digest").toBe("emits-other");
 expect(check([],["--crate-name","a","src/lib.rs","--crate-type","lib","--emit=dep-info,metadata,link,asm"])).toBe("emits-other");
});

test("metadata is rebased only where every old hash occurs exactly once, and exchanged hashes do not chain",()=>{
 const one="00112233445566778899aabbccddeeff",two="ffeeddccbbaa99887766554433221100",three="0f1e2d3c4b5a69788796a5b4c3d2e1f0";
 const bytes=Buffer.concat([Buffer.from("head"),svhBytesV1(one),Buffer.from("mid"),svhBytesV1(two),Buffer.from("tail")]);
 const swapped=rebaseMetadataV1(bytes,[[one,two],[two,one]])!;
 expect(swapped.equals(Buffer.concat([Buffer.from("head"),svhBytesV1(two),Buffer.from("mid"),svhBytesV1(one),Buffer.from("tail")]))).toBe(true);
 expect(rebaseMetadataV1(bytes,[[three,one]])).toBeUndefined();
 expect(rebaseMetadataV1(Buffer.concat([bytes,svhBytesV1(one)]),[[one,three]])).toBeUndefined();
 expect(rebaseMetadataV1(bytes,[])!.equals(bytes)).toBe(true);
 expect(bytes.indexOf(svhBytesV1(one))).toBe(4);
});

test("the listing of the compiler is read as the crate hash and the hashes of the crates it saw",()=>{
 const text="Crate info:\nname a-abc\nhash c70e4f6bfb6ab291ba5563e0628b7dc5 stable_crate_id StableCrateId(1)\n=External Dependencies=\n1 std-1f hash 96d575a8ae82913213e113d6a1496be4 host_hash None kind Unconditional public\n20 b-bbb hash 34126f20fcfb8b97fd59f2a944b38506 host_hash None kind Unconditional public\n";
 expect(parseListRootV1(text)).toEqual({svh:"c70e4f6bfb6ab291ba5563e0628b7dc5",dependencies:[["std-1f","96d575a8ae82913213e113d6a1496be4"],["b-bbb","34126f20fcfb8b97fd59f2a944b38506"]]});
 expect(parseListRootV1("nothing")).toBeUndefined();
});

type Library={rlib:string;rmeta:string};
type Pipeline={root:string;deps:string};
const run=(args:readonly string[],cwd:string)=>spawnSync(rustc![0]!,[...args],{cwd,encoding:"utf8",env:environment as NodeJS.ProcessEnv});
const depName=(name:string,kind:"rlib"|"rmeta")=>"lib"+name+"-"+name+"."+kind;
function library(pipeline:Pipeline,name:string,source:string,externs:readonly string[],mode:"metadata"|"code",extra:readonly string[]=[]):{status:number;stderr:string;library:Library}{
 const file=join(pipeline.root,name+"-"+sha(source).slice(0,8)+".rs");writeFileSync(file,source);
 const link=mode==="code",args=["--edition","2021","--crate-name",name,"--crate-type","lib","--emit",link?"dep-info,metadata,link":"dep-info,metadata","-Zembed-metadata=no","-C","metadata="+name,"-C","extra-filename=-"+name,"--out-dir",pipeline.deps,"-L","dependency="+pipeline.deps,...externs.flatMap(dependency=>link?["--extern",dependency+"="+join(pipeline.deps,depName(dependency,"rlib")),"--extern",dependency+"="+join(pipeline.deps,depName(dependency,"rmeta"))]:["--extern",dependency+"="+join(pipeline.deps,depName(dependency,"rmeta"))]),...extra,file];
 const result=run(args,pipeline.root);
 return{status:result.status??1,stderr:result.stderr.split(pipeline.root).join("<root>"),library:{rlib:join(pipeline.deps,depName(name,"rlib")),rmeta:join(pipeline.deps,depName(name,"rmeta"))}};
}
function binary(pipeline:Pipeline,externs:readonly string[],extra:readonly string[]=[]):{status:number;stderr:string;output:string}{
 const file=join(pipeline.root,"main.rs");writeFileSync(file,"fn main(){ println!(\"{}\", b::run()); }\n");
 const out=join(pipeline.root,"main-bin");
 const result=run(["--edition","2021","--crate-name","main","-Zembed-metadata=no","-L","dependency="+pipeline.deps,...externs.flatMap(dependency=>["--extern",dependency+"="+join(pipeline.deps,depName(dependency,"rlib")),"--extern",dependency+"="+join(pipeline.deps,depName(dependency,"rmeta"))]),...extra,"-o",out,file],pipeline.root);
 if(result.status!==0)return{status:result.status??1,stderr:result.stderr,output:""};
 const executed=spawnSync(out,[],{encoding:"utf8"});
 return{status:executed.status??1,stderr:executed.stderr,output:executed.stdout.trim()};
}
const pipeline=(label:string):Pipeline=>{const root=directory(label),deps=join(root,"deps");mkdirSync(deps,{recursive:true});return{root,deps};};
const fileDigest=(path:string)=>{try{return sha(readFileSync(path));}catch{return null;}};
const outcome=(result:{status:number;stderr:string})=>result.status===0?"ok":"error:"+(/error(\[E\d+\])?: [^\n]*/u.exec(result.stderr)?.[0]??result.stderr.slice(0,80));

for(const row of vectors.cases.filter(row=>row.rustc&&(row.equal||row.observable==="check"))){
 real("compiler law (check chain): "+row.label+(row.equal?": the dependant's check result against the old library is the one against the new, and it rebases onto the new":": the result changes, so a cutoff here would hide a diagnostic"),()=>{
  const oldWorld=pipeline("check-old"),newWorld=pipeline("check-new");
  expect(library(oldWorld,"a",row.old,[],"metadata").status).toBe(0);
  expect(library(newWorld,"a",row.new,[],"metadata").status).toBe(0);
  const against=library(oldWorld,"b",row.consumer,["a"],"metadata"),recompiled=library(newWorld,"b",row.consumer,["a"],"metadata");
  expect(against.status,against.stderr).toBe(0);
  if(row.equal){
   expect(outcome(recompiled)).toBe(outcome(against));
   expect(writeDependenciesV1(against.library.rmeta,rustc!,environment)).toBeDefined();
   const target=pipeline("check-rebased");
   expect(library(target,"a",row.new,[],"metadata").status).toBe(0);
   for(const suffix of["",policy.sidecars.dependencies])copyFileSync(against.library.rmeta+suffix,join(target.deps,depName("b","rmeta")+suffix));
   expect(rebaseRestoredUnitV1({outputs:[join(target.deps,depName("b","rmeta"))],directories:[target.deps],digest:fileDigest,inner:rustc!,environment})).toBe(true);
   const dependant=library(target,"c","pub fn h() -> u32 { b::run() }\n",["a","b"],"metadata");
   expect(dependant.status,dependant.stderr).toBe(0);
  }else{
   expect(digestOf(row.old)===digestOf(row.new),"the classifier refuses").toBe(false);
   expect(outcome(recompiled),"the dependant's check result differs").not.toBe(outcome(against));
  }
 },180000);
}

real("compiler law (why code needs the exports digest): a dependant's object may call an instance the old library defined and the new one does not, with or without shared generics, and the exports digests of the two libraries differ",()=>{
 const row=vectors.cases.find(row=>row.label.startsWith("shared generic instance"))!;
 for(const flag of["-Zshare-generics=yes","-Zshare-generics=no"]){
  const full=pipeline("code-full"),old=pipeline("code-old"),target=pipeline("code-rebased"),extra=[flag];
  expect(library(full,"a",row.new,[],"code",extra).status).toBe(0);
  expect(library(full,"b",row.consumer,["a"],"code",extra).status).toBe(0);
  expect(binary(full,["b"],extra).status,"the full rebuild links").toBe(0);
  expect(library(old,"a",row.old,[],"code",extra).status).toBe(0);
  const consumer=library(old,"b",row.consumer,["a"],"code",extra);expect(consumer.status,consumer.stderr).toBe(0);
  expect(writeDependenciesV1(consumer.library.rmeta,rustc!,environment)).toBeDefined();
  expect(library(target,"a",row.new,[],"code",extra).status).toBe(0);
  for(const suffix of[".rlib",".rmeta",".rmeta"+policy.sidecars.dependencies])copyFileSync(consumer.library.rlib.replace(/\.rlib$/u,suffix),join(target.deps,"libb-b"+suffix));
  expect(rebaseRestoredUnitV1({outputs:[join(target.deps,"libb-b.rmeta")],directories:[target.deps],digest:fileDigest,inner:rustc!,environment})).toBe(true);
  const linked=binary(target,["b"],extra);
  expect(linked.status,flag+": the rebased object still refers to the instance of the old library, so it does not link").not.toBe(0);
  expect(linked.stderr).toContain("Undefined symbols");
  expect(exportsDigestV1(readFileSync(join(old.deps,"liba-a.rlib"))),flag+": the exports name the difference").not.toBe(exportsDigestV1(readFileSync(join(full.deps,"liba-a.rlib"))));
 }
},180000);

real("compiler law: the crate hash listed by the compiler occurs exactly once in the metadata of the crate and of a dependant, and in no rlib",()=>{
 const p=pipeline("hash");
 const a=library(p,"a","pub fn f(x: u32) -> u32 { x + 1 }\n",[],"code");const b=library(p,"b","pub fn run() -> u32 { a::f(1) }\n",["a"],"code");
 expect(a.status).toBe(0);expect(b.status,b.stderr).toBe(0);
 const listedA=writeDependenciesV1(a.library.rmeta,rustc!,environment),listedB=writeDependenciesV1(b.library.rmeta,rustc!,environment);
 expect(listedA).toBeDefined();expect(listedB).toBeDefined();
 const hashA=JSON.parse(readFileSync(listedA!,"utf8")).svh as string,tableB=JSON.parse(readFileSync(listedB!,"utf8")).dependencies as [string,string][];
 expect(tableB.find(([id])=>id==="a-a")?.[1],"the dependant lists the library by name and filename suffix").toBe(hashA);
 const count=(bytes:Buffer,needle:Buffer)=>{let at=0,found=0;while((at=bytes.indexOf(needle,at))>=0){found++;at++;}return found;};
 expect(count(readFileSync(a.library.rmeta),svhBytesV1(hashA))).toBe(1);
 expect(count(readFileSync(b.library.rmeta),svhBytesV1(hashA))).toBe(1);
 expect(count(readFileSync(b.library.rlib),svhBytesV1(hashA))).toBe(0);
 expect(listedB).toBe(dependenciesFileV1(b.library.rmeta));
});

real("compiler law (metadata chain): without the rebase the dependant of a dependant fails with E0460, with it the chain checks and a changed signature is refused",()=>{
 const oldA="pub fn f(x: u32) -> u32 { x + 1 }\n",newA="pub fn f(x: u32) -> u32 { x + 2 }\n",b="pub fn g() -> u32 { a::f(1) }\n",c="pub fn h() -> u32 { a::f(1) + b::g() }\n";
 const first=pipeline("chain-old");
 expect(library(first,"a",oldA,[],"metadata").status).toBe(0);
 const oldB=library(first,"b",b,["a"],"metadata");expect(oldB.status,oldB.stderr).toBe(0);
 expect(writeDependenciesV1(oldB.library.rmeta,rustc!,environment)).toBeDefined();
 const second=pipeline("chain-new");
 expect(library(second,"a",newA,[],"metadata").status).toBe(0);
 copyFileSync(oldB.library.rmeta,join(second.deps,"libb-b.rmeta"));copyFileSync(oldB.library.rmeta+policy.sidecars.dependencies,join(second.deps,"libb-b.rmeta"+policy.sidecars.dependencies));
 const stale=library(second,"c",c,["a","b"],"metadata");
 expect(stale.status,"a library compiled against the old hash is refused").not.toBe(0);expect(stale.stderr).toContain("E0460");
 expect(rebaseRestoredUnitV1({outputs:[join(second.deps,"libb-b.rmeta")],directories:[second.deps],digest:fileDigest,inner:rustc!,environment})).toBe(true);
 const fresh=library(second,"c",c,["a","b"],"metadata");expect(fresh.status,fresh.stderr).toBe(0);
 const hashNow=currentHashV1(join(second.deps,"liba-a.rmeta"),fileDigest,rustc!,environment);
 expect(JSON.parse(readFileSync(join(second.deps,"libb-b.rmeta"+policy.sidecars.dependencies),"utf8")).dependencies.find(([id]:[string,string])=>id==="a-a")[1]).toBe(hashNow);
 expect(rebaseRestoredUnitV1({outputs:[join(second.deps,"libb-b.rmeta")],directories:[second.deps],digest:fileDigest,inner:rustc!,environment}),"a second rebase has nothing to do").toBe(true);
 const missing=pipeline("chain-missing");
 copyFileSync(oldB.library.rmeta,join(missing.deps,"libb-b.rmeta"));
 expect(rebaseRestoredUnitV1({outputs:[join(missing.deps,"libb-b.rmeta")],directories:[missing.deps],digest:fileDigest,inner:rustc!,environment}),"a unit without its sidecar cannot be proven consistent").toBe(false);
},180000);

test("identity sidecars name the current bytes of a metadata file and a changed file loses its identity",()=>{
 const root=directory("identity"),rmeta=join(root,"liba-a.rmeta"),rlib=join(root,"liba-a.rlib");
 writeFileSync(rmeta,"meta");writeFileSync(rlib,"lib");
 const identity="a".repeat(64);
 writeIdentitiesV1({outputs:[rmeta,rlib],digest:fileDigest,basis:"b".repeat(64),identity:()=>identity,inner:["false"],environment});
 expect(interfaceIdentityV1(rmeta,sha("meta"))).toBe("iface:"+identity);
 expect(interfaceIdentityV1(rmeta,sha("other")),"bytes changed behind the wrapper").toBeUndefined();
 expect(interfaceIdentityV1(join(root,"unknown.rmeta"),sha("meta"))).toBeUndefined();
 expect(interfaceIdentityV1(rlib,sha("lib")),"code files are never identified by interface").toBeUndefined();
 expect(existsSync(identityFileV1(rmeta))).toBe(true);expect(existsSync(identityFileV1(rlib))).toBe(false);
 writeIdentitiesV1({outputs:[rmeta],digest:fileDigest,basis:"b".repeat(64),identity:undefined,inner:["false"],environment});
 expect(interfaceIdentityV1(rmeta,sha("meta")),"a unit that does not qualify has no identity").toBeUndefined();
});

test("a newly discovered path scope replaces a memoized interface identity even when the output bytes match",()=>{
 const path=join(directory("identity-scope"),"liba-a.rmeta"),identity="d".repeat(64),scoped="e".repeat(64);
 writeFileSync(path,"metadata");
 const input={outputs:[path],entry:{dependencies:[],environment:[]},producer:true,identityOf:()=>identity,neutralName:(name:string)=>name,readFile:()=>null,digest:fileDigest,inner:["false"],environment};
 settleUnitInterfaceV1(input);
 expect(interfaceIdentityV1(path,sha("metadata"))).toBe("iface:"+identity);
 settleUnitInterfaceV1({...input,identityScope:["cwd="+dirname(path)],identityOf:()=>scoped});
 expect(interfaceIdentityV1(path,sha("metadata"))).toBe("iface:"+scoped);
});

real("compiler law (closure): a restored unit is admitted only against the dependency generation it was compiled against, for libraries and for proc-macro libraries",()=>{
 const macro=(body:string)=>"extern crate proc_macro; use proc_macro::TokenStream;\n#[proc_macro] pub fn one(_: TokenStream) -> TokenStream { \""+body+"\".parse().unwrap() }\n";
 const build=(label:string,body:string)=>{
  const here=pipeline(label),file=join(here.root,"m.rs");writeFileSync(file,macro(body));
  const made=run(["--edition","2021","--crate-name","m","--crate-type","proc-macro","-C","metadata=m","-C","extra-filename=-m","--out-dir",here.deps,file],here.root);expect(made.status,made.stderr).toBe(0);
  const dependant=join(here.root,"b.rs");writeFileSync(dependant,"pub fn g() -> u32 { m::one!() }\n");
  const unit=run(["--edition","2021","--crate-name","b","--crate-type","lib","--emit","dep-info,metadata,link","-Zembed-metadata=no","-C","metadata=b","-C","extra-filename=-b","--out-dir",here.deps,"-L","dependency="+here.deps,"--extern","m="+join(here.deps,"libm-m."+(process.platform==="darwin"?"dylib":process.platform==="win32"?"dll":"so")),dependant],here.root);expect(unit.status,unit.stderr).toBe(0);
  expect(writeDependenciesV1(join(here.deps,"libb-b.rmeta"),rustc!,environment)).toBeDefined();
  return here;
 };
 const old=build("closure-old","1u32"),next=build("closure-new","2u32");
 const outputs=(here:Pipeline)=>[join(here.deps,"libb-b.rmeta")],input=(here:Pipeline)=>({outputs:outputs(here),directories:[here.deps],digest:fileDigest,inner:rustc!,environment});
 expect(restoredClosureViolationV1(input(old)),"the generation the unit was compiled against admits it").toBeUndefined();
 expect(dependencyLibrariesV1([old.deps]).has("m-m"),"a proc-macro library is a dependency").toBe(true);
 const mixed=pipeline("closure-mixed");
 for(const name of readdirSync(next.deps).filter(name=>name.includes("-m.")))copyFileSync(join(next.deps,name),join(mixed.deps,name));
 for(const name of readdirSync(old.deps).filter(name=>name.includes("b-b")))copyFileSync(join(old.deps,name),join(mixed.deps,name));
 const violation=restoredClosureViolationV1(input(mixed));
 expect(violation,"a unit restored against another generation of the macro is refused").toContain("m-m");
 const user=join(mixed.root,"c.rs");writeFileSync(user,"pub fn h() -> u32 { b::g() }\n");
 const refused=run(["--edition","2021","--crate-name","c","--crate-type","lib","--emit","metadata","-Zembed-metadata=no","-L","dependency="+mixed.deps,"--extern","b="+join(mixed.deps,"libb-b.rmeta"),"--out-dir",mixed.deps,user],mixed.root);
 expect(refused.status,"the compiler itself cannot load the mixed generations").not.toBe(0);
 expect(/E04(60|63)/u.test(refused.stderr),refused.stderr).toBe(true);
 const absent=pipeline("closure-sidecar-less");
 for(const name of readdirSync(old.deps).filter(name=>!name.endsWith(policy.sidecars.dependencies)))copyFileSync(join(old.deps,name),join(absent.deps,name));
 expect(restoredClosureViolationV1(input(absent)),"without its sidecar the compiler is asked and the closure still matches").toBeUndefined();
},180000);

test("a missing library in a declared Cargo unit directory prevents cache reuse",()=>{
 const fixture=vectors.closure,oracle=spawnSync("python3",["-I",join(here,"🐍️.py"),join(here,"🔣️.json"),join(here,"../🧬️schema/🔣️.json"),"closure"],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 const actual=fixture.cases.map(row=>{
  const root=directory("closure-path"),output=join(root,"consumer.rmeta");
  const dirs=row.paths.map(path=>join(root,path));
  for(const path of dirs)mkdirSync(path,{recursive:true});
  writeFileSync(output,svhBytesV1(fixture.expectedSvh));
  writeFileSync(dependenciesFileV1(output),JSON.stringify({version:1,svh:fixture.expectedSvh,dependencies:[[fixture.crate,fixture.expectedSvh]]}));
  for(const artifact of row.artifacts){
   const path=join(root,artifact.path),content=Buffer.from(artifact.hash);
   writeFileSync(path,content);
   writeFileSync(identityFileV1(path),JSON.stringify({version:1,sha256:sha(content),svh:artifact.hash}));
  }
  const input={outputs:[output],directories:dirs,digest:fileDigest,inner:["false"],environment};
  const code=restoredClosureViolationV1(input)===undefined;
  const metadata=rebaseRestoredUnitV1(input);
  expect({code,metadata},row.label).toEqual({code:row.code,metadata:row.metadata});
  return {code,metadata};
 });
 expect(actual).toEqual(JSON.parse(oracle.stdout));
});

const member=(name:string,data:Buffer)=>{const header=Buffer.alloc(60,0x20);header.write(name,0,"latin1");header.write(String(data.length),48,"latin1");header.write("`\n",58,"latin1");return Buffer.concat([header,data,data.length%2?Buffer.from("\n"):Buffer.alloc(0)]);};
const gnuArchive=(names:string[])=>{const body=Buffer.alloc(4+names.length*4);body.writeUInt32BE(names.length,0);return Buffer.concat([Buffer.from("!<arch>\n"),member("/",Buffer.concat([body,...names.map(name=>Buffer.from(name+"\0"))]))]);};
const bsdArchive=(names:string[])=>{const strings=Buffer.concat(names.map(name=>Buffer.from(name+"\0"))),table=Buffer.alloc(4+names.length*8+4);table.writeUInt32LE(names.length*8,0);let at=0;names.forEach((name,index)=>{table.writeUInt32LE(at,4+index*8);table.writeUInt32LE(0,8+index*8);at+=name.length+1;});table.writeUInt32LE(strings.length,4+names.length*8);const label=Buffer.from("__.SYMDEF SORTED\0\0\0\0");return Buffer.concat([Buffer.from("!<arch>\n"),member("#1/"+label.length,Buffer.concat([label,table,strings]))]);};

test("an archive's symbol table is read in the GNU and in the BSD layout, in any order, and the digest names exactly the defined symbols",()=>{
 const names=["_ZN1a1fE","_ZN5alloc7raw_vec6RawVecINtCs_1a1SE8grow_oneE","b"];
 for(const make of[gnuArchive,bsdArchive]){
  expect(archiveSymbolsV1(make(names))).toEqual([...names].sort());
  expect(exportsDigestV1(make(names))).toBe(exportsDigestV1(make([...names].reverse())));
  expect(exportsDigestV1(make(names))).not.toBe(exportsDigestV1(make(names.slice(1))));
  expect(exportsDigestV1(make(names))).not.toBe(exportsDigestV1(make([...names,"c"])));
 }
 expect(exportsDigestV1(Buffer.from("not an archive"))).toBeUndefined();
 expect(unitExportsV1(["liba.rmeta"],()=>null)).toBeUndefined();
 expect(unitExportsV1(["liba.rlib"],()=>null)).toBeNull();
 expect(unitExportsV1(["liba.rlib"],()=>gnuArchive(["x"]))).toBe(exportsDigestV1(gnuArchive(["x"])));
});

test("a code unit qualifies at opt-level 0 and loses the interface identity under optimisation, bitcode or LTO",()=>{
 const args=(extra:string[])=>["--crate-name","a","src/lib.rs","--crate-type","lib","--emit=dep-info,metadata","-C","embed-bitcode=no",...extra];
 const check=(extra:string[])=>{const parsed=parseRustcUnitV1(args(extra));return interfaceEligibilityV1(parsed,args(extra));};
 expect(check([])).toBeUndefined();
 expect(check(["-C","opt-level=0","-C","debuginfo=2","-Zshare-generics=no"])).toBeUndefined();
 expect(check(["-C","opt-level=3"])).toBe("optimised");
 expect(check(["-C","opt-level=s"])).toBe("optimised");
 expect(check(["-C","lto=thin"])).toBe("codegen:lto");
 expect(check(["-C","linker-plugin-lto"])).toBe("codegen:linker-plugin-lto");
 expect(check(["-C","embed-bitcode=yes"])).toBe("embed-bitcode");
 expect(check(["--emit=dep-info,metadata,asm"])).toBe("emits-other");
});

real("compiler law (code tier): the exports digest follows exactly the edits after which a rebased dependant stops linking, and the masked source follows the edits that renumber definitions",()=>{
 const digestOfRlib=(pipeline:Pipeline,source:string)=>{const made=library(pipeline,"a",source,[],"code",["-Zshare-generics=no"]);expect(made.status,made.stderr).toBe(0);return exportsDigestV1(readFileSync(made.library.rlib));};
 const base="pub struct S;\nfn p(x: u32) -> u32 { x + 1 }\npub fn f(x: u32) -> u32 { p(x) }\npub fn v() -> u32 { let mut v: Vec<S> = Vec::new(); v.push(S); v.len() as u32 }\n";
 const sameExports=digestOfRlib(pipeline("exports-a"),base.replace("{ x + 1 }","{ x + 2 }"));
 expect(sameExports,"a private body edit leaves the exports alone").toBe(digestOfRlib(pipeline("exports-b"),base));
 expect(digestOfRlib(pipeline("exports-c"),base.replace("let mut v: Vec<S> = Vec::new(); v.push(S); v.len() as u32","0")),"a body that stops instantiating Vec<S>::push changes the exports").not.toBe(sameExports);
 const closure=base.replace("{ x + 1 }","{ let h = |v: u32| v + 1; h(x) }");
 expect(digestOf(closure),"a closure in a body changes the masked source").not.toBe(digestOf(base));
},180000);

test("the canary samples by key, compares outputs with the crate hashes cleared and turns the interface identity off on a mismatch",()=>{
 const fixture={files:[{name:"liba.rlib",hex:"ffeeddccbbaa99887766554433221100"+"aa".repeat(40)},{name:"liba.rmeta",hex:"aa".repeat(8)+"ffeeddccbbaa99887766554433221100"+"bb".repeat(8)}],hashes:["00112233445566778899aabbccddeeff","0011223344556677889900aabbccddee"]};
 const oracle=spawnSync("python3",["-I",join(here,"🐍️.py"),join(here,"🔣️.json"),join(here,"../🧬️schema/🔣️.json"),"canary",JSON.stringify(fixture)],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 const files=fixture.files.map(file=>({name:file.name,bytes:Buffer.from(file.hex,"hex")}));
 const digest=normalizedOutputDigestV1(files,fixture.hashes);
 expect(digest).toBe(oracle.stdout.trim());
 const other=files.map(file=>({...file,bytes:Buffer.from(file.bytes).fill(1,0,8)}));
 expect(normalizedOutputDigestV1(other,fixture.hashes),"bytes outside the hashes count").not.toBe(digest);
 expect(normalizedOutputDigestV1(files,[]),"the hashes are cleared").not.toBe(digest);
 const keys=Array.from({length:4096},(_,index)=>sha(String(index)));
 const due=keys.filter(canaryDueV1).length;
 expect(due).toBeGreaterThan(4096/policy.canary.sampleOneIn/2);expect(due).toBeLessThan(4096/policy.canary.sampleOneIn*2);
 expect(keys.map(canaryDueV1)).toEqual(keys.map(canaryDueV1));
 expect(canaryFaultV1("a","a")).toBeUndefined();
 const fault=canaryFaultV1("a","b")!;expect(fault.fault).toBe("interface-canary-mismatch");
 const root=directory("canary");expect(interfaceDisabledV1(root)).toBeUndefined();
 disableInterfaceV1(root,fault,"liba");expect(interfaceDisabledV1(root)).toBe("interface-canary-mismatch:liba");
});

// proof build 1795926244.349589: a result is never reused for another build of the siblings this file reads
