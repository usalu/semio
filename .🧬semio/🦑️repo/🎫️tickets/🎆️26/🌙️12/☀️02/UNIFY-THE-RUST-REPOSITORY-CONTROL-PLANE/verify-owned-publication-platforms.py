"""🪟 Qualify the portable Workspace report transaction and cross-link its Windows test executable."""

import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

from windows_cross_tools import WINDOWS_CROSS_TARGET, configure_windows_cross_tools

repo, root, generated, art = (Path(arg).resolve() for arg in sys.argv[1:])
host_status = json.loads(subprocess.check_output([repo, "--repo", root, "--lang=en", "capacity", "status", "--json"], timeout=8))
headroom = host_status["evaluation"]["headroomMegabytes"]
if headroom < 512:
    print("Physical available capacity above existing floor:", headroom, flush=True)
    sys.exit(75)

framework = root / "🧰️framework/🔨️modules"
workspace = framework / "📁️filesystem/📝️workspace"
source = workspace / "🦀️.rs"
source_hash = framework / "🔏️hash/📦️packages/🦀️rust/🦀️.rs"
rustc, = Path.home().glob(".rustup/toolchains/*/bin/rustc")
out = generated / "owned-publication"
out.mkdir(exist_ok=True)
sha = lambda path: hashlib.sha256(path.read_bytes()).hexdigest()

def compile_rust(*args, environment=None):
    """🔗 Invoke the pinned compiler over the authentic authored source."""
    command = ["/usr/bin/time", "-l", rustc, "--edition=2021", *args]
    subprocess.run(command, cwd=root, env=environment, timeout=35, check=True)

def optional(value):
    """🧪 Encode one neutral optional string for Rust."""
    return "None" if value is None else "Some(" + json.dumps(value, ensure_ascii=False) + ")"

rows = json.loads((workspace / "owned_file/cases.json").read_bytes())
def prediction(row):
    """🧮 Derive the effect from independent Python path replacement."""
    from tempfile import TemporaryDirectory
    with TemporaryDirectory(prefix="model-", dir=out) as name:
        target = Path(name) / "report"
        stage = target.with_name("stage")
        if row["before"] is not None:
            target.write_text(row["before"])
        stage.write_text("candidate")
        if row["intervening"] is not None:
            target.write_text(row["intervening"])
        current = target.read_text() if target.exists() else None
        if row["cancel"]:
            status = "cancelled"
        elif current != row["before"]:
            status = "conflict"
        else:
            status = "published"
            os.replace(stage, target)
        stage.unlink(missing_ok=True)
        return status, target.read_text()

for row in rows:
    assert prediction(row) == (row["status"],row["after"]), row["case"]
print(f"Independent Python file replacement oracle: {len(rows)} effects", flush=True)

literal = "\n".join(
    f'({json.dumps(row["case"])},{optional(row["before"])},{optional(row["intervening"])},'
    f'{str(row["cancel"]).lower()},{json.dumps(row["status"])},{json.dumps(row["after"])}),'
    for row in rows
)
probe = out / "probe.rs"
probe.write_text("""use semio_framework_filesystem_workspace::{ErrorKind,Workspace};
use std::{cell::Cell,fs,path::PathBuf};
fn main() {
    let owner = PathBuf::from(std::env::args_os().nth(1).expect("physical test root"));
    for (name,before,intervening,cancel,status,after) in [
@ROWS@
    ] {
        let root=owner.join(name);
        fs::create_dir(&root).unwrap();
        let workspace=Workspace::new(&root).unwrap();
        workspace.ensure_owned_directory("reports").unwrap();
        let reports=Workspace::new(root.join("reports")).unwrap();
        let target=root.join("reports/Bericht-🦑.json");
        if let Some(bytes)=before {fs::write(&target,bytes).unwrap();}
        let expected=reports.entry_facts("Bericht-🦑.json",&||false).unwrap();
        let checks=Cell::new(0);
        let admissible=|| {
            checks.set(checks.get()+1);
            if checks.get()==2 { if let Some(bytes)=intervening {fs::write(&target,bytes).unwrap();} }
            Ok(())
        };
        let polls=Cell::new(0);
        let cancelled=|| { polls.set(polls.get()+1); cancel && polls.get()==3 };
        let result=reports.publish_owned_file("Bericht-🦑.json","stage",b"candidate",expected.as_ref(),&cancelled,&admissible);
        let actual=match result {
            Ok(facts)=>{
                assert_eq!(facts.physical_identity(),reports.entry_facts("Bericht-🦑.json",&||false).unwrap().unwrap().physical_identity());
                "published"
            },
            Err(failure)=>{
                assert!(!failure.committed);
                match failure.error.kind{
                    ErrorKind::Cancelled=>"cancelled",
                    ErrorKind::Conflict=>"conflict",
                    other=>panic!("Unexpected publication error {other:?}"),
                }
            },
        };
        assert_eq!(status,actual,"{name}");
        assert_eq!(after,fs::read_to_string(target).unwrap(),"{name}");
        assert!(!root.join("reports/stage").exists());
        drop((reports,workspace));
        fs::remove_dir_all(&root).unwrap();
        println!("{name}={actual}");
    }
}
""".replace("@ROWS@",literal))
env = dict(os.environ)
configure_windows_cross_tools(env, generated)
compiler = env["CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER"]
subprocess.run(
    [compiler, "-x", "c", "-", "-c", "-o", out / "win32-layout.obj"],
    input="""#include <stddef.h>
#include <windows.h>
_Static_assert(FileRenameInfo == 3, "rename class");
_Static_assert(FileDispositionInfo == 4, "disposition class");
_Static_assert(offsetof(FILE_RENAME_INFO, RootDirectory) == 8, "parent");
_Static_assert(offsetof(FILE_RENAME_INFO, FileNameLength) == 16, "length");
_Static_assert(offsetof(FILE_RENAME_INFO, FileName) == 20, "UTF-16 name");
_Static_assert(sizeof(FILE_DISPOSITION_INFO) == 1, "disposition");
""", text=True, timeout=15, check=True,
)
print("Pinned Windows SDK agrees on rename and disposition ABI", flush=True)
for target in ["aarch64-apple-darwin", WINDOWS_CROSS_TARGET]:
    stage = out / target
    stage.mkdir(exist_ok=True)
    hash_lib = stage / "libsemio_framework_hash.rlib"
    workspace_lib = stage / "libsemio_framework_filesystem_workspace.rlib"
    compile_rust("--target",target,"--crate-name","semio_framework_hash","--crate-type=rlib",source_hash,"-o",hash_lib)
    compile_rust("--target",target,"--crate-name","semio_framework_filesystem_workspace","--crate-type=rlib",source,
                 "--extern",f"semio_framework_hash={hash_lib}","-o",workspace_lib)
    windows = target == WINDOWS_CROSS_TARGET
    executable = stage / ("probe.exe" if windows else "probe")
    linker = ["-C", "linker=" + env["CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER"]] if windows else []
    compile_rust("--target",target,"--crate-name","owned_file_publication_probe",*linker,probe,
                 "-L",f"dependency={stage}","--extern",f"semio_framework_filesystem_workspace={workspace_lib}",
                 "-o",executable,environment=env)
    if windows:
        readobj = Path(env["CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER"]).with_name("llvm-readobj")
        metadata = subprocess.check_output([readobj,"--file-headers","--coff-imports",executable],text=True,timeout=10)
        assert "IMAGE_FILE_MACHINE_AMD64" in metadata and "SetFileInformationByHandle" in metadata
        (stage/"imports.txt").write_text(metadata)
    else:
        art.mkdir(exist_ok=True)
        subprocess.run([executable,art],timeout=10,check=True)
    print(json.dumps({"target":target,"sha256":sha(executable),"path":str(executable),"executed":not windows}),flush=True)
