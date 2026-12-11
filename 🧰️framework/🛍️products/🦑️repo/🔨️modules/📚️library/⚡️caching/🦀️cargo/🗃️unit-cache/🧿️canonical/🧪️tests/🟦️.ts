/** 🧿️ Contract: one key has one canonical output. Two machines that compile the same unit and get different crate hashes (here a procedural macro that iterates a `HashMap`, which differs between two runs of one compiler) converge on the first output the fleet holds before anything is keyed against it, so the key of a dependant is the same on both; a restore never replaces an output a machine already served for a key by one with another crate hash while the fleet could still deliver the canonical one. The crate hash is read from the `.rmeta` without a compiler and equals the compiler's own answer and an independent Python reading.
 * @see ./🐍️oracle/🐍️.py */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {copyFileSync,existsSync,linkSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,statSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {requireTestToolV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {sha256V1,unitKeyV1} from "../../🔏️key/🟦️.ts";
import {cargoScratchBaseV1} from "../../🧪️tests/🏖️scratch/🟦️.ts";
import {canonicalTextV1,convergeV1,fileCrateHashV1,judgeCanonicalV1,outputsCrateHashV1,readCanonicalV1,recordCanonicalV1,rmetaCrateHashV1,replaceFileV1,stashFilesV1,UNIT_CANONICAL_POLICY_V1} from "../🟦️.ts";

const python=requireTestToolV1("python"),oracle=fileURLToPath(new URL("./🐍️oracle/🐍️.py",import.meta.url)),rustc=process.env.SEMIO_TEST_RUSTC??"rustc",environment={...process.env,RUSTC_BOOTSTRAP:"1"};
const roots:string[]=[],made=(prefix:string):string=>{const path=mkdtempSync(join(cargoScratchBaseV1(),prefix));roots.push(path);return path;};
afterAll(()=>{for(const path of roots)rmSync(path,{recursive:true,force:true});});
const compile=(arguments_:readonly string[],directory:string)=>{const run=spawnSync(rustc,[...arguments_],{cwd:directory,encoding:"utf8",env:environment});expect(run.status,run.stderr).toBe(0);};
const compilerHash=(rmeta:string):string=>spawnSync(rustc,["-Z","ls=root",rmeta],{encoding:"utf8",env:environment}).stdout.split("\n").find(line=>line.startsWith("hash "))!.split(" ")[1]!;

const workspace=made("canonical-"),sources=join(workspace,"src");
mkdirSync(sources,{recursive:true});
writeFileSync(join(sources,"mac.rs"),'extern crate proc_macro;use proc_macro::TokenStream;use std::collections::HashMap;#[proc_macro]pub fn table(_:TokenStream)->TokenStream{let mut m=HashMap::new();for(i,n)in["alpha","beta","gamma","delta","eps","zeta","eta","theta"].iter().enumerate(){m.insert(*n,i);}let mut s=String::from("pub fn t()->Vec<(&\'static str,usize)>{vec![");for(k,v)in&m{s+=&format!("({:?},{}),",k,v);}s+="]}";s.parse().unwrap()}\n');
writeFileSync(join(sources,"fx.rs"),"mac::table!();\npub const D: &str = include_str!(\"../data.json\");\n");
writeFileSync(join(workspace,"data.json"),'{"a":1}\n');
writeFileSync(join(sources,"plain.rs"),"pub const P: &str = include_str!(\"../data.json\");\n");
const macros=join(workspace,"macros");mkdirSync(macros);
compile(["--crate-name","mac","--crate-type","proc-macro","--edition","2021","src/mac.rs","--out-dir",macros,"-C","metadata=aa","-C","extra-filename=-aa","--extern","proc_macro"],workspace);
const macro=join(macros,readdirSync(macros).find(name=>/^(?:lib)?mac-aa\./u.test(name))!);
const produce=(label:string):string=>{
 const out=join(workspace,label);mkdirSync(out,{recursive:true});
 compile(["--crate-name","fx","--crate-type","lib","--edition","2021","--emit=metadata,link","--out-dir",out,"-C","metadata=bb","-C","extra-filename=-bb","--extern","mac="+macro,"src/fx.rs"],workspace);
 return out;
};
const rmetaOf=(out:string):string=>join(out,"libfx-bb.rmeta");
const filesOf=(out:string):string[]=>["libfx-bb.rmeta","libfx-bb.rlib"].map(name=>join(out,name));
const dependantKey=(out:string):string=>unitKeyV1({toolchain:"t",normalized:["--crate-name","dep"],sourceSha256:sha256V1("pub fn g()"),externs:[{name:"fx",sha256:sha256V1(readFileSync(rmetaOf(out)))}],environment:[]});

let attempt=0;
const diverging=():[string,string]=>{
 const first=produce("first-"+attempt);
 for(let tries=0;tries<12;tries++){const second=produce("second-"+attempt+"-"+tries);if(compilerHash(rmetaOf(second))!==compilerHash(rmetaOf(first))){attempt++;return[first,second];}}
 throw Error("the macro fixture gave one crate hash twelve times");
};

test("the crate hash read from the .rmeta equals the compiler's answer and an independent Python reading, for the host and for WebAssembly, and nothing is read from a file that is no .rmeta",()=>{
 const [first,second]=diverging(),host=[rmetaOf(first),rmetaOf(second)];
 const wasm=join(workspace,"wasm");mkdirSync(wasm,{recursive:true});
 const target=spawnSync(rustc,["--crate-name","wx","--crate-type","lib","--edition","2021","--target","wasm32-wasip2","--emit=metadata","--out-dir",wasm,"src/plain.rs"],{cwd:workspace,encoding:"utf8",env:environment});
 const all=[...host,...target.status===0?[join(wasm,"libwx.rmeta")]:[]];
 const ask=spawnSync(python,["-I",oracle,...all],{encoding:"utf8"});expect(ask.status,ask.stderr).toBe(0);
 const model=JSON.parse(ask.stdout) as Record<string,string|null>;
 for(const path of all){const expected=path.endsWith("libwx.rmeta")?undefined:compilerHash(path);if(expected!==undefined)expect(fileCrateHashV1(path),path).toBe(expected);expect(fileCrateHashV1(path),path).toBe(model[path]!);expect(rmetaCrateHashV1((at,length)=>readFileSync(path).subarray(at,at+length))).toBe(model[path]!);}
 expect(compilerHash(host[0]!)).not.toBe(compilerHash(host[1]!));
 expect(fileCrateHashV1(join(first,"libfx-bb.rlib"))).toBeUndefined();
 expect(fileCrateHashV1(join(first,"missing.rmeta"))).toBeUndefined();
 expect(outputsCrateHashV1(filesOf(first))).toBe(compilerHash(host[0]!));
 expect(outputsCrateHashV1([join(first,"libfx-bb.rlib")],()=>"f".repeat(32)),"outputs this reader does not know ask the compiler").toBe("f".repeat(32));
 expect(outputsCrateHashV1([join(first,"fx.d")])).toBeUndefined();
 const damaged=Buffer.from(readFileSync(host[0]!));damaged[UNIT_CANONICAL_POLICY_V1.rmeta.rootAt]^=0x55;
 expect(rmetaCrateHashV1((at,length)=>damaged.subarray(at,at+length))).toBeUndefined();
 expect(rmetaCrateHashV1(()=>new Uint8Array(0))).toBeUndefined();
});

test("two producers of one key with different crate hashes converge on the first output of the fleet: the keys of the dependants are equal after, and differ without",()=>{
 const [one,two]=diverging(),fleet=join(made("canonical-fleet-"),"unit");
 expect(dependantKey(one),"the hazard: two machines that keep their own output key the dependant apart").not.toBe(dependantKey(two));
 const state=made("canonical-state-"),key="cb08b031"+"0".repeat(56);
 const published=async(out:string,machine:string)=>{
  const produced=outputsCrateHashV1(filesOf(out))!;
  const result=await convergeV1({root:join(state,machine),key,produced,sources:[{origin:"fleet",adopt:async()=>{if(!existsSync(join(fleet,"libfx-bb.rmeta")))return undefined;for(const file of filesOf(out))copyFileSync(join(fleet,file.slice(out.length+1)),file);return outputsCrateHashV1(filesOf(out));}}]});
  if(!existsSync(join(fleet,"libfx-bb.rmeta"))){mkdirSync(fleet,{recursive:true});for(const file of filesOf(out))copyFileSync(file,join(fleet,file.slice(out.length+1)));}
  return result;
 };
 return(async()=>{
  const a=await published(one,"a"),b=await published(two,"b");
  expect(a.action).toBe("kept");
  expect(b.action).toBe("adopted");expect(b.svh).toBe(a.svh);expect(b.previous).not.toBe(a.svh);
  expect(outputsCrateHashV1(filesOf(two))).toBe(a.svh);
  expect(dependantKey(two)).toBe(dependantKey(one));
  expect(readCanonicalV1(join(state,"b"),key)).toMatchObject({svh:a.svh,origin:"fleet"});
  expect(readCanonicalV1(join(state,"a"),key)).toMatchObject({svh:a.svh,origin:"compiled"});
  const third=await published(one,"b");expect(third.action,"the output the machine already holds is kept").toBe("kept");
 })();
});

test("without a fleet the first output stays the record, the same output is kept, and another output replaces it only because nobody can deliver the canonical one",async()=>{
 const state=made("canonical-state-"),key="aa"+"1".repeat(62),a="a".repeat(32),b="b".repeat(32);
 expect(await convergeV1({root:state,key,produced:a,sources:[]})).toEqual({action:"kept",svh:a});
 expect(await convergeV1({root:state,key,produced:a,sources:[]})).toEqual({action:"kept",svh:a});
 expect(await convergeV1({root:state,key,produced:b,sources:[]})).toEqual({action:"replaced",svh:b,previous:a});
 expect(readCanonicalV1(state,key)?.svh).toBe(b);
 expect(await convergeV1({root:state,key,produced:a,sources:[{origin:"fleet",adopt:async()=>undefined}]})).toMatchObject({action:"replaced",svh:a});
 expect(await convergeV1({root:state,key,produced:b,sources:[{origin:"fleet",adopt:async()=>a}]})).toEqual({action:"adopted",svh:a,previous:b});
 expect(readCanonicalV1(state,key)).toMatchObject({svh:a,origin:"fleet"});
});

test("the record of a key: the first writer wins, a restore with another crate hash is judged diverged, damaged records are no records",()=>{
 const state=made("canonical-state-"),key="bb"+"2".repeat(62),a="a".repeat(32),b="b".repeat(32);
 expect(judgeCanonicalV1(state,key,a)).toEqual({state:"first"});
 expect(recordCanonicalV1(state,key,a,"local",false)).toBe(true);
 expect(recordCanonicalV1(state,key,b,"local",false),"the second writer does not win").toBe(false);
 expect(judgeCanonicalV1(state,key,a)).toEqual({state:"same",canonical:a});
 expect(judgeCanonicalV1(state,key,b)).toEqual({state:"diverged",canonical:a});
 expect(recordCanonicalV1(state,key,b,"fleet",true)).toBe(true);
 expect(judgeCanonicalV1(state,key,b)).toEqual({state:"same",canonical:b});
 const other="cc"+"3".repeat(62);
 expect(recordCanonicalV1(state,other,"not-a-hash","local",false)).toBe(true);
 expect(readCanonicalV1(state,other)).toBeUndefined();
 expect(judgeCanonicalV1(state,other,a)).toEqual({state:"first"});
});

test("an adoption that fails half way puts the compiler's own files back",()=>{
 const directory=made("canonical-stash-"),file=join(directory,"libx.rmeta");writeFileSync(file,"compiled");
 const stash=stashFilesV1([file,join(directory,"absent.rlib")]);writeFileSync(file,"half restored");
 stash.restore();expect(readFileSync(file,"utf8")).toBe("compiled");
 stash.discard();expect(existsSync(file)).toBe(true);
});

test("replacing an announced output never removes or truncates it: the name is renamed over and a peer's link keeps the old bytes",()=>{
 const directory=made("canonical-replace-"),file=join(directory,"libx.rlib"),peer=join(directory,"libx-cargo.rlib"),fresh=join(directory,"fresh");
 writeFileSync(file,"compiled");linkSync(file,peer);writeFileSync(fresh,"canonical");
 const before=statSync(file).ino;
 for(let round=0;round<50;round++){replaceFileV1(fresh,file);expect(existsSync(file)).toBe(true);}
 expect(readFileSync(file,"utf8")).toBe("canonical");expect(readFileSync(peer,"utf8")).toBe("compiled");expect(statSync(file).ino).not.toBe(before);
 expect(readdirSync(directory).filter(name=>name.endsWith(".tmp"))).toEqual([]);
 const stash=stashFilesV1([file]);writeFileSync(file,"half");stash.restore();expect(readFileSync(file,"utf8")).toBe("canonical");expect(readdirSync(directory).filter(name=>name.endsWith(".tmp"))).toEqual([]);stash.discard();
});

test("the messages exist in English and German and fill every placeholder",()=>{
 for(const kind of["adopted","replaced","refused","moved"] as const){
  const values={crate:"c",key:"k",produced:"p",canonical:"q",previous:"r",restored:"s"};
  for(const language of["en","de"] as const){const text=canonicalTextV1(kind,values,language);expect(text.length).toBeGreaterThan(10);expect(text).not.toContain("{");}
 }
 expect(canonicalTextV1("adopted",{crate:"c",key:"k",produced:"p",canonical:"q"},"en")).not.toBe(canonicalTextV1("adopted",{crate:"c",key:"k",produced:"p",canonical:"q"},"de"));
});
