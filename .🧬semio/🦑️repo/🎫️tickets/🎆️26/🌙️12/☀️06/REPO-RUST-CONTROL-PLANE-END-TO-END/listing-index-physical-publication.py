"""🧪 Exercise the current atomic filesystem port in a disposable publication fixture."""
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

root=next(Path(".").glob("🧰*/🛍*/🦑*/🔨*/🎫*tickets"))
source=next(root.glob("🗄*/🦀*")).read_text().split("impl TicketStore for FileTicketStore {",1)[1]
method=re.search(r"    fn replace_file\(.*?\n    }",source,re.S)[0]
suite=next(root.glob("🧪*/📇*/🦀*")).read_text()
test=re.search(r"fn same_process_publishers_expose_only_complete_index_documents\(\).*?\n}",suite,re.S)[0]
fixture=next(root.glob("🧪*/🧫*/listing-index-publication.json"))
import json
values=json.loads(fixture.read_text())
test=re.sub(r"    let fixture: Value = .*?;\n","",test)
for name in ("committed","replacement"):
    test=test.replace(f'fixture["{name}"].as_str().unwrap()',json.dumps(values[name],ensure_ascii=False))
harness=r'''
type TicketResult<T>=Result<T,String>;
struct TicketError;
impl TicketError { fn store(error:String)->String { error } }
fn dir_name(path:&str)->String { std::path::Path::new(path).parent().unwrap().to_string_lossy().to_string() }
struct FileTicketStore;
impl FileTicketStore {
 fn new()->Self { Self }
 fn create_directory(&self,path:&str)->TicketResult<()> { std::fs::create_dir_all(path).map_err(|error| error.to_string()) }
 fn read(&self,path:&str)->TicketResult<String> { std::fs::read_to_string(path).map_err(|error| error.to_string()) }
'''+method+'\n}\n#[test]\n'+test
with tempfile.TemporaryDirectory(dir=Path(__file__).parent/"🗑️generated",prefix="ip-") as directory:
    work=Path(directory).resolve()
    toolchain=Path.home()/".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
    binary=work/"test"
    env={**os.environ,"TMPDIR":str(work),"SEMIO_TEST_ARTIFACT_DIR":str(work),"SDKROOT":"/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk"}
    args=[toolchain/"bin/rustc","--edition=2021","--test"]
    if sys.argv[1:]:
        for target in sys.argv[1:]:
            subprocess.run([*args,"--target",target,"--emit=metadata","-o",work/("test-"+target+".rmeta"),"-"],
                           input=harness,text=True,check=True,env=env)
            print("ticket replacement Rust metadata",target)
        raise SystemExit(0)
    subprocess.run([*args,"-o",binary,"-"],input=harness,text=True,check=True,env=env)
    raise SystemExit(subprocess.run([binary],env=env).returncode)
