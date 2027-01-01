"""🧪 By hand: does an absolute path in a macro's expansion (`include_bytes!` of a file it read, as wit-bindgen and wasmtime do) change the compiler's hash of the crate, although the crate, its files and its cache key are the same? The same toy workspace in two folders, each with a cache of its own, as on two machines. usage: svh.py <bun> <wrapper script>"""
import glob,json,os,shutil,subprocess,sys,tempfile
bun,script=sys.argv[1:3];W=tempfile.mkdtemp(prefix="um-",dir="/var/tmp")
HEAD='use proc_macro::TokenStream;\n#[proc_macro]\npub fn answer(_: TokenStream) -> TokenStream {\n    let file = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("asked.txt");\n    let size = std::fs::read(&file).unwrap().len();\n'
KINDS={"no path":'    format!("pub const SIZE: usize = {size};").parse().unwrap()\n}\n',
"include_bytes of an absolute path":'    format!("pub const SIZE: usize = {size}; const _: &[u8] = include_bytes!({file:?});").parse().unwrap()\n}\n',
"include_bytes of a path beside the manifest":'    let _ = &file; format!("pub const SIZE: usize = {size}; const _: &[u8] = include_bytes!(concat!(env!(\\"CARGO_MANIFEST_DIR\\"), \\"/asked.txt\\"));").parse().unwrap()\n}\n'}
def run(place,kind):
    root=f"{W}/{place}/{abs(hash(kind))%1000}";ws=root+"/ws"
    def put(p,t):os.makedirs(os.path.dirname(ws+"/"+p),exist_ok=True);open(ws+"/"+p,"w").write(t)
    put("Cargo.toml",'[workspace]\nresolver = "2"\nmembers = ["pathmacro","pathuser","above"]\n[profile.dev]\ndebug = 0\ntrim-paths = "object"\n')
    put("Cargo.toml",'[workspace]\nresolver = "2"\nmembers = ["pathmacro","pathuser","above"]\n[profile.dev]\ndebug = 0\n')
    put("pathmacro/Cargo.toml",'[package]\nname = "pathmacro"\nversion = "0.1.0"\nedition = "2021"\n[lib]\nproc-macro = true\n');put("pathmacro/src/lib.rs",HEAD+KINDS[kind])
    put("pathuser/Cargo.toml",'[package]\nname = "pathuser"\nversion = "0.1.0"\nedition = "2021"\n[dependencies]\npathmacro = { path = "../pathmacro" }\n');put("pathuser/src/lib.rs","pathmacro::answer!();\n");put("pathuser/asked.txt","abc")
    put("above/Cargo.toml",'[package]\nname = "above"\nversion = "0.1.0"\nedition = "2021"\n[dependencies]\npathuser = { path = "../pathuser" }\n');put("above/src/lib.rs","pub fn size() -> usize { pathuser::SIZE }\n")
    env={k:v for k,v in os.environ.items() if k not in("SEMIO_REMOTE_CACHE_ENDPOINT","RUSTFLAGS")};lane=root+"/cache/l/a";os.makedirs(lane)
    env.update(RUSTC_WRAPPER=bun,RUSTC=script,SEMIO_CAS_ROOT=root+"/cas",SEMIO_UNIT_CACHE_ROOT=root+"/cache",SEMIO_UNIT_CACHE_LANE="a",SEMIO_UNIT_CACHE_LANE_ROOT=lane,SEMIO_UNIT_CACHE_WORKSPACE_ROOT=ws,SEMIO_UNIT_CACHE_SLOTS="4",CARGO_TARGET_DIR=lane+"/t",CARGO_INCREMENTAL="0",CARGO_NET_OFFLINE="true",RUSTFLAGS=f"--remap-path-prefix={ws}=/semio/workspace")
    r=subprocess.run(["cargo","build","-p","above"],cwd=ws,env=env,capture_output=True,text=True,timeout=80);assert r.returncode==0,r.stderr[-1500:]
    keys={}
    for line in open(root+"/cache/x/a.jsonl"):
        e=json.loads(line)
        if e["kind"]=="miss":keys[e["crate"]]=e["key"][:8]
    svh={}
    for p in glob.glob(lane+"/t/**/*.semio-deps",recursive=True):
        t=open(p).read();n=os.path.basename(p).split("-")[0][3:];svh[n]=json.loads(t).get("svh","?")[:8] if t.startswith("{") else t.split('"svh"')[1][3:12]
    return keys,svh
try:
    for kind in KINDS:
        a,b=run("first",kind),run("second-place",kind)
        print(kind);
        for c in("pathmacro","pathuser","above"):print(f"   {c:10} key {a[0].get(c)} {b[0].get(c)} {'same' if a[0].get(c)==b[0].get(c) else 'DIFFERS'}   hash {a[1].get(c)} {b[1].get(c)} {'same' if a[1].get(c)==b[1].get(c) else 'DIFFERS'}",flush=True)
finally:shutil.rmtree(W)
