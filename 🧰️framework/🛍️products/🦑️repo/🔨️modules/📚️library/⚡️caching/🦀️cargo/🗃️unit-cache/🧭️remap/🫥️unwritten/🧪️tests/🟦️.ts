import {expect,test} from "bun:test";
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
const events=(cache:string,lane:string):Row[]=>{const path=join(cache,"x",lane+".jsonl");return existsSync(path)?readFileSync(path,"utf8").split("\n").filter(Boolean).map(line=>JSON.parse(line) as Row):[];};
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
 writeFileSync(join(workspace,"Cargo.toml"),'[workspace]\nresolver = "2"\nmembers = ["pathmacro","pathuser"]\n[profile.dev]\ndebug = 0\n');
 writeFileSync(join(workspace,"pathmacro","Cargo.toml"),'[package]\nname = "pathmacro"\nversion = "0.1.0"\nedition = "2021"\n[lib]\nproc-macro = true\n');
 writeFileSync(join(workspace,"pathmacro","build.rs"),`fn main() {\n    println!("cargo:rerun-if-changed=build.rs");\n    let out = std::env::var("OUT_DIR").unwrap();\n${row.writes?'    std::fs::write(std::path::Path::new(&out).join("written.txt"), "x").unwrap();\n':""}    println!("cargo:rustc-env=${row.name}={out}");\n}\n`);
 writeFileSync(join(workspace,"pathmacro","src","lib.rs"),`use proc_macro::TokenStream;\n#[proc_macro]\npub fn answer(_: TokenStream) -> TokenStream {\n    if std::env::var("PATHMACRO_NEVER_SET").is_ok() {\n        std::fs::write(std::path::Path::new(env!("${row.name}")).join("x.rs"), "").unwrap();\n    }\n    "42u32".parse().unwrap()\n}\n`);
 writeFileSync(join(workspace,"pathuser","Cargo.toml"),'[package]\nname = "pathuser"\nversion = "0.1.0"\nedition = "2021"\n[dependencies]\npathmacro = { path = "../pathmacro" }\n');
 writeFileSync(join(workspace,"pathuser","src","lib.rs"),"pub fn value() -> u32 { pathmacro::answer!() }\n");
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
    format!("{{ const _: &[u8] = include_bytes!({file:?}); {size}u32 + ${adds}u32 + match option_env!(\\"PATHMACRO_ASKED\\") {{ Some(text) => text.len() as u32, None => 0 }} }}").parse().unwrap()
}
`;

test.skipIf(process.platform==="win32")("a shared macro restores nothing a build would have made differently: the program of every lane prints what its own inputs say, and only units whose inputs are the same are served",async()=>{
 const root=mkdtempSync(join(base,"uh-")),workspace=join(root,"ws"),cache=join(root,"cache"),seen:object[]=[];
 for(const crate of fixture.crates)mkdirSync(join(workspace,crate,"src"),{recursive:true});
 writeFileSync(join(workspace,"Cargo.toml"),'[workspace]\nresolver = "2"\nmembers = ["pathmacro","pathuser"]\n[profile.dev]\ndebug = 0\n');
 writeFileSync(join(workspace,"pathmacro","Cargo.toml"),'[package]\nname = "pathmacro"\nversion = "0.1.0"\nedition = "2021"\n[lib]\nproc-macro = true\n');
 writeFileSync(join(workspace,"pathmacro","build.rs"),`fn main() {\n    println!("cargo:rerun-if-changed=build.rs");\n    println!("cargo:rustc-env=${fixture.listed}={}", std::env::var("OUT_DIR").unwrap());\n}\n`);
 writeFileSync(join(workspace,"pathuser","Cargo.toml"),'[package]\nname = "pathuser"\nversion = "0.1.0"\nedition = "2021"\n[dependencies]\npathmacro = { path = "../pathmacro" }\n');
 writeFileSync(join(workspace,"pathuser","src","main.rs"),'fn main() { println!("{}", pathmacro::answer!()); }\n');
 for(const row of fixture.honesty){
  writeFileSync(join(workspace,"pathmacro","src","lib.rs"),asking(row.adds));writeFileSync(join(workspace,"pathuser","asked.txt"),row.file);
  const run=await build(workspace,cache,row.lane,{...row.environment,SEMIO_CAS_ROOT:join(root,"cas")});expect(run.code,run.output).toBe(0);
  const kind=(crate:string)=>events(cache,row.lane).filter(event=>event.crate===crate&&(event.kind==="hit"||event.kind==="miss")).at(-1)?.kind;
  seen.push({change:row.change,prints:spawnSync(join(cache,"l",row.lane,"t","debug","pathuser"),{encoding:"utf8"}).stdout.trim(),macro:kind("pathmacro"),user:kind("pathuser")});
 }
 expect(seen).toEqual(fixture.honesty.map(row=>({change:row.change,prints:row.prints,macro:row.macro,user:row.user})));
},300000);
