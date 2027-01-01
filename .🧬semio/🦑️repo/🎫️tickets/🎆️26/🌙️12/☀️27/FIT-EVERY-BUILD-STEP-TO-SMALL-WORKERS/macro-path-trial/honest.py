"""🧪 By hand: may the cache restore a unit that a build would have made differently, now that the macro is shared between lanes? Two toy crates, real Cargo, offline, own folders. usage: honest.py <bun> <wrapper script>"""
import glob,hashlib,json,os,shutil,subprocess,sys,tempfile
bun,script=sys.argv[1:3];W=tempfile.mkdtemp(prefix="um-",dir="/var/tmp");ws=W+"/ws"
def put(p,t):
    p=ws+"/"+p;os.makedirs(os.path.dirname(p),exist_ok=True);open(p,"w").write(t)
MACRO='''use proc_macro::TokenStream;
#[proc_macro]
pub fn answer(_: TokenStream) -> TokenStream {
    let file = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("asked.txt");
    let size = std::fs::read(&file).unwrap().len();
    if std::env::var("WIT_BINDGEN_DEBUG").is_ok() { let _ = env!("DEBUG_OUTPUT_DIR"); return "7000u32".parse().unwrap(); }
    format!("{{ const _: &[u8] = include_bytes!({file:?}); {size}u32 + PLUS + match option_env!(\\"PATHMACRO_ASKED\\") {{ Some(text) => text.len() as u32, None => 0 }} }}").parse().unwrap()
}
'''
put("Cargo.toml",'[workspace]\nresolver = "2"\nmembers = ["pathmacro","pathuser"]\n[profile.dev]\ndebug = 0\n')
put("pathmacro/Cargo.toml",'[package]\nname = "pathmacro"\nversion = "0.1.0"\nedition = "2021"\n[lib]\nproc-macro = true\n')
put("pathmacro/build.rs",'fn main() {\n    println!("cargo:rerun-if-changed=build.rs");\n    let out = std::env::var("OUT_DIR").unwrap();\n    println!("cargo:rustc-env=DEBUG_OUTPUT_DIR={out}");\n}\n')
put("pathuser/Cargo.toml",'[package]\nname = "pathuser"\nversion = "0.1.0"\nedition = "2021"\n[dependencies]\npathmacro = { path = "../pathmacro" }\n')
put("pathuser/src/main.rs",'fn main() { println!("{}", pathmacro::answer!()); }\n')
def lay(plus="1",asked="abc"):put("pathmacro/src/lib.rs",MACRO.replace("PLUS",plus+"u32"));put("pathuser/asked.txt",asked)
def build(lane,**more):
    root=f"{W}/cache/l/{lane}";os.makedirs(root,exist_ok=True);env={k:v for k,v in os.environ.items() if k not in("SEMIO_REMOTE_CACHE_ENDPOINT","RUSTFLAGS","WIT_BINDGEN_DEBUG")}
    env.update(RUSTC_WRAPPER=bun,RUSTC=script,SEMIO_CAS_ROOT=W+"/cas",SEMIO_UNIT_CACHE_ROOT=W+"/cache",SEMIO_UNIT_CACHE_LANE=lane,SEMIO_UNIT_CACHE_LANE_ROOT=root,SEMIO_UNIT_CACHE_SLOTS="4",CARGO_TARGET_DIR=root+"/t",CARGO_INCREMENTAL="0",CARGO_NET_OFFLINE="true",**more)
    r=subprocess.run(["cargo","build","-p","pathuser"],cwd=ws,env=env,capture_output=True,text=True,timeout=60);assert r.returncode==0,r.stderr[-1500:]
    seen={}
    for line in open(f"{W}/cache/x/{lane}.jsonl"):
        e=json.loads(line)
        if e["kind"] in("hit","miss"):seen[e["crate"]]=e["kind"]
    return subprocess.run([root+"/t/debug/pathuser"],capture_output=True,text=True).stdout.strip(),seen.get("pathmacro"),seen.get("pathuser")
ok=True
def tell(name,got,want):
    global ok;ok&=got==want;print("ok " if got==want else "BAD",name,got,"" if got==want else f"wanted {want}",flush=True)
try:
    lay();tell("first lane",build("a"),("4","miss","miss"));tell("second lane, nothing changed",build("b"),("4","hit","hit"))
    lay(asked="abcdef");tell("a file the macro reads changed",build("c"),("7","hit","miss"))
    lay();tell("a variable it asks for is set",build("d",PATHMACRO_ASKED="xx"),("6","hit","miss"))
    tell("the same variable, another value",build("e",PATHMACRO_ASKED="xxx"),("7","hit","miss"))
    lay(plus="10");tell("the macro itself changed",build("f"),("13","miss","miss"))
    lay();tell("the macro is debugged",build("g",WIT_BINDGEN_DEBUG="1"),("7000","miss","miss"))
    tell("back to the beginning",build("h"),("4","hit","hit"))
finally:shutil.rmtree(W)
print("all as wanted" if ok else "NOT as wanted");sys.exit(0 if ok else 1)
