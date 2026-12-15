import {expect,test} from "bun:test";
import {spawn,spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,symlinkSync,unlinkSync,writeFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {wrapRustcV1} from "../../📜️script.ts";
import {cargoScratchSessionV1} from "../🏖️scratch/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

/** 🪪️ Contract: two cuts of identical content that differ only in their root path (`<state>/c/<digest>`) give the same crate identity wherever identity is a function of content: the unit-cache key, the crate hash (SVH) of the output and a unit-cache hit for every crate of the second cut. Cargo's own `-C metadata` is the one identity that follows the path (a package outside the workspace root is hashed by its absolute path, `🌎️hub` against its `../` dependencies); it is cut-independent when the workspace root encloses every path package or the manifest is reached through one stable alias. Cargo and the pinned compiler are the third-party oracle; `🐍️.py` is the independent rule.
 * @see https://doc.rust-lang.org/cargo/reference/workspaces.html */
const here=fileURLToPath(new URL(".",import.meta.url)),script=resolve(here,"../../📜️script.ts"),cargo=process.env.SEMIO_TEST_CARGO??"cargo",base=cargoScratchSessionV1();
type Row={kind:string;crate:string;key?:string|null};
const events=(cache:string,lane:string):Row[]=>{const path=join(cache,"x",lane+".jsonl");return existsSync(path)?readFileSync(path,"utf8").split("\n").filter(Boolean).map(line=>JSON.parse(line) as Row):[];};
type Layout={workspaceRoot:string;members:readonly string[];outsidePackages:readonly string[];manifest:string;alias?:string;unitCache:boolean;cargoMetadataEqual:boolean};
const layoutOf=(root:string,layout:Layout)=>{
 const write=(path:string,text:string)=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);};
 const members=layout.members.map(member=>member.replace(/^hub\//u,""));
 write(join(root,layout.manifest),`cargo-features = ["trim-paths"]\n[workspace]\nresolver = "2"\nmembers = [${layout.workspaceRoot==="hub"?`"member"`:members.map(member=>`"${member}"`).join(",")}]\n[profile.dev]\ntrim-paths = "object"\n`);
 for(const[name,row]of Object.entries(fixture.crates)){
  const directory=layout.outsidePackages.includes(name)||layout.workspaceRoot==="."?join(root,name):join(root,"hub",name);
  write(join(directory,"Cargo.toml"),`[package]\nname = "${name}"\nversion = "0.1.0"\nedition = "2021"\n[dependencies]\n${row.dependencies.map(dependency=>`${dependency} = { path = "${layout.outsidePackages.includes(dependency)&&layout.workspaceRoot!=="."?"../../":"../"}${dependency}" }\n`).join("")}`);
  write(join(directory,"src","lib.rs"),`pub fn ${name}() -> u32 { ${row.dependencies.map(dependency=>`${dependency}::${dependency}() + `).join("")}1 }\n`);
 }
};
function build(manifest:string,cache:string,lane:string):Promise<{code:number;output:string}>{
 const laneRoot=join(cache,"l",lane);mkdirSync(laneRoot,{recursive:true});
 const environment:Record<string,string|undefined>={...process.env,RUSTC_WRAPPER:process.execPath,RUSTC:script,SEMIO_UNIT_CACHE_ROOT:cache,SEMIO_UNIT_CACHE_LANE:lane,SEMIO_UNIT_CACHE_LANE_ROOT:laneRoot,SEMIO_UNIT_CACHE_SLOTS:"4",SEMIO_UNIT_CACHE_FOCUS:"none",CARGO_TARGET_DIR:join(laneRoot,"t"),CARGO_TERM_COLOR:"never"};
 for(const name of["RUSTC_WORKSPACE_WRAPPER","CARGO_BUILD_RUSTC_WRAPPER","CARGO_INCREMENTAL","RUSTFLAGS","CARGO_ENCODED_RUSTFLAGS"])delete environment[name];
 return new Promise(done=>{const child=spawn(cargo,["build","-v","--manifest-path",manifest],{cwd:dirname(manifest),env:environment as NodeJS.ProcessEnv,stdio:["ignore","pipe","pipe"]});let output="";child.stdout.on("data",chunk=>{output+=String(chunk);});child.stderr.on("data",chunk=>{output+=String(chunk);});child.on("close",code=>done({code:code??1,output}));});
}
const metadataOf=(output:string):Record<string,string>=>Object.fromEntries([...output.matchAll(/--crate-name (\w+) .*? -C metadata=([0-9a-f]+)/gu)].map(match=>[match[1]!,match[2]!]));
const hashOf=(rmeta:string):string|undefined=>spawnSync(process.env.SEMIO_TEST_RUSTC??"rustc",["-Z","ls=root",rmeta],{encoding:"utf8",env:{...process.env,RUSTC_BOOTSTRAP:"1"}}).stdout.split("\n").find(line=>line.startsWith("hash "))?.split(" ")[1];

const oracle=spawnSync(testPythonV1()??"python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))],{encoding:"utf8"});
const predicted=oracle.status===0?JSON.parse(oracle.stdout) as Record<string,boolean>:{};

test("the independent rule predicts which layouts keep Cargo's crate identity across cuts",()=>{
 expect(oracle.status,oracle.stderr).toBe(0);
 expect(predicted).toEqual(Object.fromEntries(Object.entries(fixture.layouts as Record<string,Layout>).map(([name,layout])=>[name,layout.cargoMetadataEqual])));
});

for(const[name,layout]of Object.entries(fixture.layouts as Record<string,Layout>))test.skipIf(process.platform==="win32")(`${name}: Cargo's metadata follows the cut path only as the rule says, and the unit cache is cut-independent`,async()=>{
 const root=mkdtempSync(join(base,`ci-${name}-`)),cache=join(root,"cache"),lane="a1",seen:Record<string,string>[]=[],outputs:Record<string,string>[]=[],keys:Record<string,string|null|undefined>[]=[];const bodies:Record<string,string[]>={};
 try{
  for(const[index,cut]of fixture.cuts.entries()){
   const cutRoot=join(root,"h","c",cut);layoutOf(cutRoot,layout);
   const alias=layout.alias,entry=alias===undefined?cutRoot:join(root,"h",alias);
   if(alias!==undefined){try{unlinkSync(entry);}catch{}symlinkSync(cutRoot,entry);}
   const before=events(cache,lane).length,run=await build(join(entry,layout.manifest),cache,lane);expect(run.code,run.output).toBe(0);
   seen.push(metadataOf(run.output));
   const rows=events(cache,lane).slice(before);
   keys.push(Object.fromEntries(rows.filter(row=>row.kind==="hit"||row.kind==="miss"||row.kind==="compile").map(row=>[row.crate,row.key])));
   if(index===1&&layout.unitCache){const fresh=[...run.output.matchAll(/^\s+Fresh (\S+) /gmu)].map(match=>match[1]!);expect([...new Set([...rows.filter(row=>row.kind==="hit").map(row=>row.crate),...fresh])].sort(),"the second cut compiles nothing: the unit cache hits, or Cargo itself finds the unit fresh".split("\n").map(line=>line.slice(0,160)).join("\n")).toEqual(fixture.expect.secondCutServed);expect(rows.filter(row=>row.kind!=="hit").map(row=>row.kind+" "+row.crate)).toEqual([]);}
   const target=join(cache,"l",lane,"t","debug","deps"),svh:Record<string,string>={};
   for(const crate of Object.keys(fixture.crates)){const file=existsSync(target)?spawnSync("sh",["-c",`ls "${target}"/lib${crate}-*.rmeta | head -1`],{encoding:"utf8"}).stdout.trim():"";const hash=file===""?undefined:hashOf(file);if(hash!==undefined)svh[crate]=hash;}
   outputs.push(svh);
   if(layout.unitCache){const named=Object.fromEntries([...run.output.matchAll(/--crate-name (\w+) .*? -C extra-filename=(-[0-9a-f]+)/gu)].map(match=>[match[1]!,match[2]!]));for(const crate of Object.keys(fixture.crates)){const file=join(target,`lib${crate}${named[crate]}.rmeta`);expect(existsSync(file),"the restored file carries the name Cargo asked for: "+file).toBe(true);const bytes=readFileSync(file);expect(bytes.includes(Buffer.from(named[crate]!)),"and its bytes hold nothing of Cargo's suffix").toBe(false);(bodies[crate]??=[]).push(createHash("sha256").update(bytes).digest("hex"));}}
  }
  const equal=Object.keys(fixture.crates).every(crate=>seen[0]![crate]!==undefined&&seen[0]![crate]===seen[1]![crate]);
  expect(equal,JSON.stringify(seen)).toBe(layout.cargoMetadataEqual);
  expect(equal).toBe(predicted[name]);
  if(layout.unitCache){for(const[crate,digests]of Object.entries(bodies))expect(digests[1],"the metadata of "+crate+" restored for the second Cargo identity is the metadata the first one compiled").toBe(digests[0]);expect(outputs[0],"the crate hash of the output is the same in both cuts").toEqual(outputs[1]);expect(keys[1]).toEqual(keys[0]);}
 }finally{if(!process.env.SEMIO_TEST_KEEP)rmSync(root,{recursive:true,force:true});}
},240000);

/** 🪪️ The crate hash (SVH) of a unit that mounts a module and `include_str!`s a file is a function of the file names the compiler recorded. Cargo's `--remap-path-scope=object` (the repository's `trim-paths`) leaves those names unremapped, so the plain compiler gives the same content another crate hash in each cut (the oracle below, measured on `control-physical`, `value-retirement` and `derive-expansion`); the wrapper gives the scope `all` and the hash is equal. */
function sourceUnit(cut:string,root:string,scope:string):{argv:string[];pkg:string;lane:string;out:string}{
 const checkout=join(root,"h","c",cut),pkg=join(checkout,"fw","p","rust"),lane=join(root,"lane"+cut),out=join(lane,"o");
 mkdirSync(pkg,{recursive:true});mkdirSync(out,{recursive:true});mkdirSync(join(checkout,".cargo"),{recursive:true});writeFileSync(join(checkout,".cargo","config.toml"),"");writeFileSync(join(checkout,"Cargo.toml"),"[workspace]\n");writeFileSync(join(pkg,"Cargo.toml"),"");
 writeFileSync(join(checkout,"fw","lib.rs"),'#[path="m.rs"] pub mod m;\npub const S:&str=include_str!("d.json");\n');writeFileSync(join(checkout,"fw","m.rs"),"pub fn g()->u8{1}\n");writeFileSync(join(checkout,"fw","d.json"),"{}");
 return{pkg,lane,out,argv:["--crate-name","srcunit","--edition=2021",join(pkg,"../../lib.rs"),"--error-format=json","--json=diagnostic-rendered-ansi,artifacts,future-incompat","--crate-type","lib","--emit=dep-info,metadata,link","-C","opt-level=3","-C","embed-bitcode=no",scope,"--remap-path-prefix="+pkg+"=srcunit-0.1.0","--remap-path-prefix="+lane+"=/cargo/build-dir","-C","metadata=abc","-C","extra-filename=-abc","--out-dir",out]};
}
const rustc=(()=>{const sysroot=spawnSync("rustc",["--print","sysroot"],{cwd:here,encoding:"utf8"}).stdout.trim();return sysroot===""?undefined:join(sysroot,"bin","rustc");})();
const crateHash=(rmeta:string):string|undefined=>spawnSync(rustc!,["-Z","ls=root",rmeta],{encoding:"utf8",env:{...process.env,RUSTC_BOOTSTRAP:"1"}}).stdout.split("\n").find(line=>line.startsWith("hash "))?.split(" ")[1];
const hashIn=(out:string):string|undefined=>{const file=readdirSync(out).find(name=>name.endsWith(".rmeta"));return file===undefined?undefined:crateHash(join(out,file));};

test.skipIf(rustc===undefined||process.platform==="win32")("a module mount and an include_str! give one crate hash in every cut through the wrapper, and two through the plain compiler under Cargo's object scope",async()=>{
 const root=mkdtempSync(join(base,"ci-scope-")),plain:(string|undefined)[]=[],wrapped:(string|undefined)[]=[];
 try{
  for(const cut of fixture.cuts){
   const raw=sourceUnit(cut,root,"--remap-path-scope=object");
   const run=spawnSync(rustc!,raw.argv.filter(argument=>!argument.startsWith("--error-format")&&!argument.startsWith("--json")),{cwd:raw.pkg,encoding:"utf8",env:{...process.env,RUSTC_BOOTSTRAP:"1"}});expect(run.status,run.stderr).toBe(0);plain.push(hashIn(raw.out));
   const unit=sourceUnit(cut+"-w",root,"--remap-path-scope=object");
   const environment={...process.env,CARGO_PKG_NAME:"srcunit",CARGO_PKG_VERSION:"0.1.0",CARGO_MANIFEST_DIR:unit.pkg,PWD:unit.pkg,HOME:join(root,"home"),CARGO_HOME:join(root,"home",".cargo"),SEMIO_UNIT_CACHE_ROOT:join(root,"u"+cut),SEMIO_UNIT_CACHE_LANE:"k5",SEMIO_UNIT_CACHE_LANE_ROOT:unit.lane,SEMIO_UNIT_CACHE_INNER:JSON.stringify([rustc]),SEMIO_UNIT_CACHE_TOOLCHAIN:"k5-test",RUSTC_BOOTSTRAP:"1"} as Record<string,string|undefined>;
   mkdirSync(environment.SEMIO_UNIT_CACHE_ROOT!,{recursive:true});process.env.SEMIO_CAS_ROOT=join(root,"cas");
   const origin=process.cwd(),write=process.stdout.write.bind(process.stdout),err=process.stderr.write.bind(process.stderr);process.stdout.write=(()=>true) as typeof process.stdout.write;process.stderr.write=(()=>true) as typeof process.stderr.write;process.chdir(unit.pkg);
   try{expect(await wrapRustcV1(unit.argv,environment,unit.pkg)).toBe(0);}finally{process.chdir(origin);process.stdout.write=write;process.stderr.write=err;}
   wrapped.push(hashIn(unit.out));
  }
  expect(plain[0]).toBeDefined();expect(plain[0],"the plain compiler records the cut path").not.toBe(plain[1]);
  expect(wrapped[0]).toBeDefined();expect(wrapped[0]).toBe(wrapped[1]);
 }finally{if(!process.env.SEMIO_TEST_KEEP)rmSync(root,{recursive:true,force:true});}
},240000);

/** 🧵️ What one key may not distinguish: the crate hash (SVH) is the same under every flag the wrapper adds or rewrites on a shared compile (front-end threads, serial back end, temporaries directory, linker arguments), and it is another under an incremental session although the unit-cache key leaves the session out (the rmeta of such a unit also differs in size). A session output therefore must never answer a lookup of a shared unit; the compiler is the third-party oracle. */
test.skipIf(rustc===undefined||process.platform==="win32")("the crate hash ignores threads, backend, temporaries and linker arguments, and differs under an incremental session",()=>{
 const root=mkdtempSync(join(base,"ci-flags-")),hashOf=(name:string,extra:string[]):string|undefined=>{
  const unit=sourceUnit("a1",root,"--remap-path-scope=all");for(const stale of readdirSync(unit.out))unlinkSync(join(unit.out,stale));const run=spawnSync(rustc!,[...unit.argv.filter(argument=>!argument.startsWith("--error-format")&&!argument.startsWith("--json")),...extra],{cwd:unit.pkg,encoding:"utf8",env:{...process.env,RUSTC_BOOTSTRAP:"1"}});
  expect(run.status,name+run.stderr).toBe(0);return hashIn(unit.out);
 };
 try{
  const plain=hashOf("plain",[]);expect(plain).toBeDefined();
  for(const[name,extra]of Object.entries({threads:["-Z","threads=4"],serial:["-Z","no-parallel-backend"],temps:["-Z","temps-dir="+join(root,"tmp")],link:["-Clink-arg=-Wl,-S"]}))expect(hashOf(name,extra),name).toBe(plain);
  const session=hashOf("session",["-C","incremental="+join(root,"inc")]);expect(session).toBeDefined();expect(session,"an incremental session gives another crate hash").not.toBe(plain);
 }finally{if(!process.env.SEMIO_TEST_KEEP)rmSync(root,{recursive:true,force:true});}
},240000);
