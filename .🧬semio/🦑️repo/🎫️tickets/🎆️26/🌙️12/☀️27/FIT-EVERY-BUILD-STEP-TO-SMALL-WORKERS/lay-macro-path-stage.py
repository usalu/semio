"""🧱 Lays the stage `a-macro-holds-no-lane-path-stage` from live's text: exact replacements, each must match once. usage, from the checkout root: python3 -I lay-macro-path-stage.py"""
import hashlib,json,os,shutil,sys
NAME="a-macro-holds-no-lane-path-stage"
S=os.path.expanduser("~/.local/share/semio/"+NAME)
U="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/"
W=U+"🧭️remap/🫥️unwritten/"
I='import {pathSensitiveV1} from "./🧭️remap/🔍️embedding/🟦️.ts";\n'
R=' assertLaneOwnedV1(settings.root,environment);\n const cargoCwd=cwd,'
rows=[(I,I+'import {unwrittenOutDirectoryEnvironmentV1} from "./🧭️remap/🫥️unwritten/🟦️.ts";\n'),(R,' environment=unwrittenOutDirectoryEnvironmentV1(environment);\n'+R)]
edits={U+"📜️core.ts":rows,U+"📜️script.ts":rows}
new={W+"🔣️.json":'''{
  "description": "EN: Names a build script sets with `cargo:rustc-env` to its OUT_DIR although it writes nothing there, and whose value the crate compiles in with `env!`. The compiler gets `directory` in place of the path of the lane, so the unit has the same bytes in every lane and on every machine. A name counts only while OUT_DIR is empty and none of its `unless` variables is set: those switch on the use of the directory. / DE: Namen, die ein Build-Skript mit `cargo:rustc-env` auf sein OUT_DIR setzt, obwohl es dort nichts schreibt, und deren Wert die Crate mit `env!` einbaut. Der Compiler erhält `directory` statt des Lane-Pfads, damit die Unit in jeder Lane und auf jeder Maschine dieselben Bytes hat. Ein Name gilt nur, solange OUT_DIR leer ist und keine seiner `unless`-Variablen gesetzt ist: Diese schalten die Nutzung des Ordners ein.",
  "directory": "/cargo/out-dir",
  "names": [
    {
      "name": "DEBUG_OUTPUT_DIR",
      "unless": ["WIT_BINDGEN_DEBUG"],
      "source": "https://github.com/bytecodealliance/wit-bindgen/blob/v0.57.1/crates/guest-rust/macro/build.rs"
    }
  ]
}
''',
W+"🟦️.ts":'''import {readdirSync} from "node:fs";
import {isAbsolute} from "node:path";
import policy from "./🔣️.json" with {type:"json"};

type Environment=Readonly<Record<string,string|undefined>>;

/** 🫥️ The compiler's environment with every listed name that holds the unit's empty `OUT_DIR` given the neutral directory name: `--remap-path-prefix` does not reach the value of `env!`, so the path of the lane would be part of the output, and every dependent would miss in every new lane.
 * @see ./🔣️.json
 * @see https://doc.rust-lang.org/cargo/reference/build-scripts.html#rustc-env */
export function unwrittenOutDirectoryEnvironmentV1(environment:Environment):Environment{
 const directory=environment.OUT_DIR;
 if(directory===undefined||!isAbsolute(directory))return environment;
 const named=policy.names.filter(row=>environment[row.name]===directory&&row.unless.every(name=>environment[name]===undefined));
 if(named.length===0)return environment;
 try{if(readdirSync(directory).length>0)return environment;}catch{return environment;}
 return Object.freeze({...environment,...Object.fromEntries(named.map(row=>[row.name,policy.directory]))});
}
''',
W+"🧪️tests/🔣️.json":'''{
  "listed": "DEBUG_OUTPUT_DIR",
  "crates": ["pathmacro", "pathuser"],
  "cases": [
    {"case": "listed-empty", "name": "DEBUG_OUTPUT_DIR", "writes": false, "environment": {}, "shared": true},
    {"case": "listed-written", "name": "DEBUG_OUTPUT_DIR", "writes": true, "environment": {}, "shared": false},
    {"case": "listed-debugging", "name": "DEBUG_OUTPUT_DIR", "writes": false, "environment": {"WIT_BINDGEN_DEBUG": "1"}, "shared": false},
    {"case": "other-name", "name": "OTHER_OUTPUT_DIR", "writes": false, "environment": {}, "shared": false}
  ],
  "honesty": [
    {"lane": "a", "change": "nothing is stored yet", "adds": 1, "file": "abc", "environment": {}, "prints": "4", "macro": "miss", "user": "miss"},
    {"lane": "b", "change": "nothing", "adds": 1, "file": "abc", "environment": {}, "prints": "4", "macro": "hit", "user": "hit"},
    {"lane": "c", "change": "a file the macro reads", "adds": 1, "file": "abcdef", "environment": {}, "prints": "7", "macro": "hit", "user": "miss"},
    {"lane": "d", "change": "an environment variable the expansion asks for", "adds": 1, "file": "abc", "environment": {"PATHMACRO_ASKED": "xx"}, "prints": "6", "macro": "hit", "user": "miss"},
    {"lane": "e", "change": "the value of that variable", "adds": 1, "file": "abc", "environment": {"PATHMACRO_ASKED": "xxx"}, "prints": "7", "macro": "hit", "user": "miss"},
    {"lane": "f", "change": "the macro itself", "adds": 10, "file": "abc", "environment": {}, "prints": "13", "macro": "miss", "user": "miss"},
    {"lane": "g", "change": "the macro is debugged", "adds": 1, "file": "abc", "environment": {"WIT_BINDGEN_DEBUG": "1"}, "prints": "7000", "macro": "miss", "user": "miss"},
    {"lane": "h", "change": "back to the beginning", "adds": 1, "file": "abc", "environment": {}, "prints": "4", "macro": "hit", "user": "hit"}
  ]
}
''',
W+"🧪️tests/🐍️.py":'''"""🐍️ Independent oracle: reads the compiled macro library of two lanes and says whether they are the same file and which of them hold the path of their lane. usage: 🐍️.py <lane root> <lane root>"""
import hashlib,json,os,sys
def library(lane):
    found=[os.path.join(folder,name) for folder,_,names in os.walk(os.path.join(lane,"t")) for name in names if name.startswith("libpathmacro") and name.endswith((".dylib",".so"))]
    bodies=set()
    for path in found:
        with open(path,"rb") as file:bodies.add(file.read())
    assert len(bodies)==1,found
    return bodies.pop()
lanes=sys.argv[1:3];bodies=[library(lane) for lane in lanes]
print(json.dumps({"same":len({hashlib.sha256(body).hexdigest() for body in bodies})==1,"holds":[os.path.realpath(lane).encode() in body or lane.encode() in body for lane,body in zip(lanes,bodies)]}))
''',
W+"🧪️tests/🟦️.ts":'''import {expect,test} from "bun:test";
import {spawn,spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {cargoScratchSessionV1} from "../../../🧪️tests/🏖️scratch/🟦️.ts";
import {canonicalOutDirectoryArgumentsV1} from "../../🟦️.ts";
import {unwrittenOutDirectoryEnvironmentV1} from "../🟦️.ts";
import policy from "../🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

const here=fileURLToPath(new URL(".",import.meta.url)),script=resolve(here,"../../../📜️script.ts"),cargo=process.env.SEMIO_TEST_CARGO??"cargo",base=cargoScratchSessionV1();
type Row={kind:string;crate:string};
const events=(cache:string,lane:string):Row[]=>{const path=join(cache,"x",lane+".jsonl");return existsSync(path)?readFileSync(path,"utf8").split("\\n").filter(Boolean).map(line=>JSON.parse(line) as Row):[];};
function build(workspace:string,cache:string,lane:string,extra:Readonly<Record<string,string|undefined>>):Promise<{code:number;output:string}>{
 const laneRoot=join(cache,"l",lane);mkdirSync(laneRoot,{recursive:true});
 const environment:Record<string,string|undefined>={...process.env,WIT_BINDGEN_DEBUG:undefined,RUSTC_WRAPPER:process.execPath,RUSTC:script,SEMIO_UNIT_CACHE_ROOT:cache,SEMIO_UNIT_CACHE_LANE:lane,SEMIO_UNIT_CACHE_LANE_ROOT:laneRoot,SEMIO_UNIT_CACHE_SLOTS:"4",CARGO_TARGET_DIR:join(laneRoot,"t"),CARGO_TERM_COLOR:"never",CARGO_INCREMENTAL:"0",CARGO_NET_OFFLINE:"true",...extra};
 for(const name of["RUSTC_WORKSPACE_WRAPPER","CARGO_BUILD_RUSTC_WRAPPER","RUSTFLAGS","CARGO_ENCODED_RUSTFLAGS","SEMIO_REMOTE_CACHE_ENDPOINT"])delete environment[name];
 return new Promise(done=>{const child=spawn(cargo,["build","-v","--manifest-path",join(workspace,"Cargo.toml"),"-p","pathuser"],{cwd:workspace,env:environment as NodeJS.ProcessEnv,stdio:["ignore","pipe","pipe"]});let output="";child.stdout.on("data",chunk=>{output+=chunk;});child.stderr.on("data",chunk=>{output+=chunk;});child.on("close",code=>done({code:code??1,output}));});
}

test("the neutral directory is the one the names of generated sources get",()=>{
 expect(canonicalOutDirectoryArgumentsV1([],"/lane/out")).toEqual(["--remap-path-prefix=/lane/out="+policy.directory]);
});

test("only a listed name that holds exactly the empty OUT_DIR is renamed; everything else stays the same object",()=>{
 const root=mkdtempSync(join(base,"unwritten-")),name=fixture.listed;
 expect(unwrittenOutDirectoryEnvironmentV1({OUT_DIR:root,[name]:root,KEPT:root})).toEqual({OUT_DIR:root,[name]:policy.directory,KEPT:root});
 for(const environment of[{},{[name]:root},{OUT_DIR:"out",[name]:"out"},{OUT_DIR:root,[name]:join(root,"below")},{OUT_DIR:root},{OUT_DIR:join(root,"missing"),[name]:join(root,"missing")},{OUT_DIR:root,[name]:root,WIT_BINDGEN_DEBUG:""}])expect(unwrittenOutDirectoryEnvironmentV1(environment)).toBe(environment);
 writeFileSync(join(root,"written.rs"),"");
 const written={OUT_DIR:root,[name]:root};expect(unwrittenOutDirectoryEnvironmentV1(written)).toBe(written);
});

for(const row of fixture.cases)test.skipIf(process.platform==="win32")(`${row.case}: a macro that compiles its OUT_DIR in is ${row.shared?"served to":"compiled again in"} the next lane with real Cargo, and an unchanged build starts no compiler`,async()=>{
 const root=mkdtempSync(join(base,"um-")),workspace=join(root,"ws"),cache=join(root,"cache"),extra={...row.environment,SEMIO_CAS_ROOT:join(root,"cas")};
 for(const crate of fixture.crates)mkdirSync(join(workspace,crate,"src"),{recursive:true});
 writeFileSync(join(workspace,"Cargo.toml"),'[workspace]\\nresolver = "2"\\nmembers = ["pathmacro","pathuser"]\\n[profile.dev]\\ndebug = 0\\n');
 writeFileSync(join(workspace,"pathmacro","Cargo.toml"),'[package]\\nname = "pathmacro"\\nversion = "0.1.0"\\nedition = "2021"\\n[lib]\\nproc-macro = true\\n');
 writeFileSync(join(workspace,"pathmacro","build.rs"),`fn main() {\\n    println!("cargo:rerun-if-changed=build.rs");\\n    let out = std::env::var("OUT_DIR").unwrap();\\n${row.writes?'    std::fs::write(std::path::Path::new(&out).join("written.txt"), "x").unwrap();\\n':""}    println!("cargo:rustc-env=${row.name}={out}");\\n}\\n`);
 writeFileSync(join(workspace,"pathmacro","src","lib.rs"),`use proc_macro::TokenStream;\\n#[proc_macro]\\npub fn answer(_: TokenStream) -> TokenStream {\\n    if std::env::var("PATHMACRO_NEVER_SET").is_ok() {\\n        std::fs::write(std::path::Path::new(env!("${row.name}")).join("x.rs"), "").unwrap();\\n    }\\n    "42u32".parse().unwrap()\\n}\\n`);
 writeFileSync(join(workspace,"pathuser","Cargo.toml"),'[package]\\nname = "pathuser"\\nversion = "0.1.0"\\nedition = "2021"\\n[dependencies]\\npathmacro = { path = "../pathmacro" }\\n');
 writeFileSync(join(workspace,"pathuser","src","lib.rs"),"pub fn value() -> u32 { pathmacro::answer!() }\\n");
 for(const lane of["a","b"]){const run=await build(workspace,cache,lane,extra);expect(run.code,run.output).toBe(0);}
 const first=events(cache,"b"),hits=first.filter(event=>event.kind==="hit").map(event=>event.crate);
 expect(fixture.crates.filter(crate=>hits.includes(crate)),JSON.stringify([events(cache,"a"),first])).toEqual(row.shared?fixture.crates:[]);
 const oracle=spawnSync(testPythonV1()??"python3",["-I",join(here,"🐍️.py"),join(cache,"l","a"),join(cache,"l","b")],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);expect(JSON.parse(oracle.stdout)).toEqual({same:row.shared,holds:[!row.shared,!row.shared]});
 const again=await build(workspace,cache,"b",extra);expect(again.code,again.output).toBe(0);
 expect(events(cache,"b").slice(first.length)).toEqual([]);
 expect(again.output).toMatch(/Fresh pathmacro /u);expect(again.output).toMatch(/Fresh pathuser /u);
},180000);

const asking=(adds:number)=>`use proc_macro::TokenStream;
#[proc_macro]
pub fn answer(_: TokenStream) -> TokenStream {
    let file = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("asked.txt");
    let size = std::fs::read(&file).unwrap().len();
    if std::env::var("WIT_BINDGEN_DEBUG").is_ok() { let _ = env!("${fixture.listed}"); return "7000u32".parse().unwrap(); }
    format!("{{ const _: &[u8] = include_bytes!({file:?}); {size}u32 + ${adds}u32 + match option_env!(\\\\"PATHMACRO_ASKED\\\\") {{ Some(text) => text.len() as u32, None => 0 }} }}").parse().unwrap()
}
`;

test.skipIf(process.platform==="win32")("a shared macro restores nothing a build would have made differently: the program of every lane prints what its own inputs say, and only units whose inputs are the same are served",async()=>{
 const root=mkdtempSync(join(base,"uh-")),workspace=join(root,"ws"),cache=join(root,"cache"),seen:object[]=[];
 for(const crate of fixture.crates)mkdirSync(join(workspace,crate,"src"),{recursive:true});
 writeFileSync(join(workspace,"Cargo.toml"),'[workspace]\\nresolver = "2"\\nmembers = ["pathmacro","pathuser"]\\n[profile.dev]\\ndebug = 0\\n');
 writeFileSync(join(workspace,"pathmacro","Cargo.toml"),'[package]\\nname = "pathmacro"\\nversion = "0.1.0"\\nedition = "2021"\\n[lib]\\nproc-macro = true\\n');
 writeFileSync(join(workspace,"pathmacro","build.rs"),`fn main() {\\n    println!("cargo:rerun-if-changed=build.rs");\\n    println!("cargo:rustc-env=${fixture.listed}={}", std::env::var("OUT_DIR").unwrap());\\n}\\n`);
 writeFileSync(join(workspace,"pathuser","Cargo.toml"),'[package]\\nname = "pathuser"\\nversion = "0.1.0"\\nedition = "2021"\\n[dependencies]\\npathmacro = { path = "../pathmacro" }\\n');
 writeFileSync(join(workspace,"pathuser","src","main.rs"),'fn main() { println!("{}", pathmacro::answer!()); }\\n');
 for(const row of fixture.honesty){
  writeFileSync(join(workspace,"pathmacro","src","lib.rs"),asking(row.adds));writeFileSync(join(workspace,"pathuser","asked.txt"),row.file);
  const run=await build(workspace,cache,row.lane,{...row.environment,SEMIO_CAS_ROOT:join(root,"cas")});expect(run.code,run.output).toBe(0);
  const kind=(crate:string)=>events(cache,row.lane).filter(event=>event.crate===crate&&(event.kind==="hit"||event.kind==="miss")).at(-1)?.kind;
  seen.push({change:row.change,prints:spawnSync(join(cache,"l",row.lane,"t","debug","pathuser"),{encoding:"utf8"}).stdout.trim(),macro:kind("pathmacro"),user:kind("pathuser")});
 }
 expect(seen).toEqual(fixture.honesty.map(row=>({change:row.change,prints:row.prints,macro:row.macro,user:row.user})));
},300000);
'''}
if os.path.exists(S):
 if json.load(open(S+"/stage.json"))["id"]!=NAME:sys.exit("other stage")
 shutil.rmtree(S)
bases={}
def put(path,text):
 os.makedirs(os.path.dirname(S+"/tree/"+path),exist_ok=True);open(S+"/tree/"+path,"w",encoding="utf8").write(text)
os.makedirs(S+"/base")
for path,pairs in edits.items():
 raw=open(path,"rb").read();digest=hashlib.sha256(raw).hexdigest();open(S+"/base/"+digest,"wb").write(raw);bases[path]=digest;text=raw.decode()
 for old,fresh in pairs:
  if text.count(old)!=1:sys.exit(f"{path}: {text.count(old)} matches for {old[:90]!r}")
  text=text.replace(old,fresh)
 put(path,text)
for path,text in new.items():bases[path]=None;put(path,text)
json.dump({"version":1,"id":NAME,"lane":"agent","title":"A macro that compiles in its unused OUT_DIR holds no lane path, so its dependents are served in every new lane","bases":bases,"deletes":[]},open(S+"/stage.json","w"),ensure_ascii=False,indent=1)
print(max(len(p) for p in bases),"longest path");print(S)
