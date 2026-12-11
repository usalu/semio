from pathlib import Path
import json
import os
import subprocess
import tempfile

ticket = Path(__file__).parent
workspace = Path("🧰️framework/🔨️modules/📁️filesystem/📝️workspace/🦀️.rs")
hash_source = Path("🧰️framework/🔨️modules/🔏️hash/📦️packages/🦀️rust/🦀️.rs")
compiler = next((Path.home()/".rustup/toolchains").glob("nightly-2026-07-20-*/bin/rustc"))
row = json.loads((workspace.parent/"🧪️tests/physical-read.json").read_text())["ownedReplacedWhileOpening"]
output = ticket/"🗑️generated"
output.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="c-",dir=output) as short:
    scratch = Path(short)
    source = scratch/"source"
    staged = scratch/"staged"
    source.write_text(row["original"])
    staged.write_text(row["replacement"])
    with source.open("rb") as fd:
        os.replace(staged, source)
        assert os.fstat(fd.fileno()).st_nlink == 0
        assert fd.read().decode() == row["original"]
        assert source.read_text() == row["replacement"]
        assert source.stat().st_nlink == 1
        assert row["expected"] == "Conflict" and not row["offered"]
    source.unlink()
    print("POSIX independently confirmed an unlinked old descriptor and a named single-link replacement.",flush=True)
    hash_library = scratch/"libsemio_framework_hash.rlib"
    workspace_library = scratch/"libsemio_framework_filesystem_workspace.rlib"
    def compile(*args):
        subprocess.run([compiler,"--edition=2021",*args],check=True)
    compile("--crate-type=rlib","--crate-name","semio_framework_hash",hash_source,"-o",hash_library)
    compile("--crate-type=rlib","--crate-name","semio_framework_filesystem_workspace",workspace,"--extern",f"semio_framework_hash={hash_library}","-o",workspace_library)
    exe = scratch/"w"
    compile(ticket/"capacity-race-witness.rs","--crate-name","capacity_race_witness","--extern",f"semio_framework_filesystem_workspace={workspace_library}","-L",f"dependency={scratch}","-o",exe)
    subprocess.run([exe,scratch,row["original"],row["replacement"],row["expected"],str(row["offered"]).lower()],check=True)
