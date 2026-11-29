"""🪨️ Compile the current SQLite owner and verify it against an existing CPU dependency cohort."""
from pathlib import Path
import json
import os
import subprocess
import sys


build = Path(sys.argv[1]).resolve()
here = Path(__file__).resolve().parent
output = here / "🗑️generated/sqlite-native"
output.mkdir(parents=True, exist_ok=True)
subset = next(Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts").glob("*en1996/*standards/*1/*subsets/*any")).resolve()
snapshot = next(subset.glob("*schema/*snapshot"))
env = os.environ | {"CARGO_MANIFEST_DIR":str(next(snapshot.glob("*packages/*rust"))), "NORM_SQLITE_FIXTURE":str(next(subset.glob("*io/*sqlite/*snapshot/*tests/*fixtures/🔣️.json")))}
paths = []
references = {}
for folder in build.glob("*/*/out"):
    paths.extend(("-L", f"dependency={folder}"))
    if next(folder.glob("*.a"), None):
        paths.extend(("-L", f"native={folder}"))
    for fp in folder.parent.glob("fingerprint/lib-*"):
        if fp.suffix: continue
        options = [file for file in folder.glob("*") if file.suffix in (".rlib", ".so", ".dll", ".dylib")]
        if len(options)==1:
            references[fp.read_text().strip()] = options[0]

def compile(owner, source, extra, target, only=None):
    manifest = json.loads(owner.read_text())
    args = ["rustc","--edition=2021","--crate-name",target.stem.removeprefix("lib"),str(source),*extra,"-o",str(target),*paths]
    for _,alias,_,fingerprint in manifest["deps"]:
        if only is not None and alias not in only: continue
        file=references[fingerprint.to_bytes(8,"little").hex()]
        args.extend(("--extern",f"{alias}={file}"))
        if file.suffix==".rlib" and file.with_suffix(".rmeta").exists():
            args.extend(("--extern",f"{alias}={file.with_suffix('.rmeta')}"))
    if subprocess.call(args,env=env):
        raise SystemExit(f"failed to compile {target.name}")

crate="semio_s_artifact_norm_en1996_model"
model=output/f"lib{crate}.rlib"
compile(next((build/"semio-s-artifact-norm-en1996-model").glob("*/fingerprint/lib-*.json")),next(snapshot.glob("*.rs")),["--crate-type=rlib","--cfg",'feature="test-support"'],model)
binary=output/("sqlite_native.exe" if os.name=="nt" else "sqlite_native")
compile(next((build/"semio-s-artifact-norm-en1996").glob("*/fingerprint/test-lib-*.json")),here/"en1996-sqlite-native.rs",["--test","--extern",f"{crate}={model}"],binary,{"semio_framework_test_original_snapshot_owners","semio_os_kernel","semio_framework_pack_json","pack"})
subprocess.run([binary],env=env,check=True)
