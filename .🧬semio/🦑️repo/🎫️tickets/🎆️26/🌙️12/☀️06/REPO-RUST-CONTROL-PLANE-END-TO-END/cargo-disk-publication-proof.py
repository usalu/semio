"""Replay Cargo disk publication cases against the relevant live Rust source."""
from hashlib import file_digest
import re
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import tomllib

ticket = Path(__file__).resolve().parent
repo = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
compiler, sdk, capsule = [Path(argument).resolve(strict=True) for argument in sys.argv[1:4]]
modules = repo / "🧰️framework/🔨️modules"
disk,lanes = [Path(argument).resolve(strict=True) for argument in sys.argv[4:6]]
mode = sys.argv[6]
libraries = ((modules / "📁️filesystem/📝️workspace", ("semio_framework_hash",)),)
edition = tomllib.loads((repo / "Cargo.toml").read_text())["workspace"]["package"]["edition"]
metadata = json.loads((capsule / "evidence.json").read_bytes())["files"]
files = capsule / "files"
for name, digest in metadata.items():
    path = files / name
    assert path.is_file() and not path.is_symlink(), path
    with path.open("rb") as stream:
        assert file_digest(stream, "sha256").hexdigest() == digest, path

def package(directory):
    manifest = directory / "📦️packages/🦀️rust/Cargo.toml"
    content = tomllib.loads(manifest.read_text())
    name = content["package"]["name"].replace("-", "_")
    package_edition = content["package"]["edition"]
    return name, edition if package_edition == {"workspace": True} else package_edition, manifest.parent / content["lib"]["path"]

links = {}
for name in ("serde", "serde_json", "semio_framework_hash"):
    archive, = files.glob(f"lib{name}-*.rlib")
    links[name] = [f"--extern={name}={path}" for path in (archive.with_suffix(".rmeta"), archive)]

with tempfile.TemporaryDirectory(prefix="s-", dir=ticket / "🗑️generated") as temporary:
    work = Path(temporary)
    env = dict(os.environ, SDKROOT=str(sdk), TMPDIR=temporary, TMP=temporary, TEMP=temporary,
               SEMIO_STAGE_TEST_ROOT=temporary, SEMIO_STAGE_TEST_CARGO=str(compiler.with_name("cargo")),
               SEMIO_TEST_ARTIFACT_DIR=temporary)
    target = Path(subprocess.check_output([compiler, "--print", "target-libdir"], text=True).strip())
    linker = target.parent / "bin/rust-lld"
    flags = [compiler, f"-Ldependency={files}", f"-Ldependency={work}",
             "-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={linker}"]
    for directory, dependencies in libraries:
        name, language, source = package(directory)
        output = work / f"lib{name}.rlib"
        subprocess.run([*flags, f"--edition={language}", f"--crate-name={name}", "--crate-type=rlib",
                        *[flag for dependency in dependencies for flag in links[dependency]], source, "-o", output],
                       cwd=repo, env=env, check=True, timeout=60)
        links[name] = [f"--extern={name}={output}"]
    program = work / "publication"
    driver = work / "driver.rs"
    shell = (ticket / "cargo-disk-publication-proof.rs").read_text()
    lane_code = (lanes / "🦀️.rs").read_text()
    def exact(text, fn):
        pattern = re.compile(r"^(?:pub(?:\(super\))? )?fn " + fn + r"\(", re.MULTILINE)
        begin = pattern.search(text).start()
        end = text.index("\n}", begin) + 2
        if "\n}" not in text[begin:end]:
            raise RuntimeError(fn)
        return text[begin:end]
    if mode == "red":
        imports = f"""use std::sync::LazyLock;
        use std::path::Path;
        #[derive(Clone, Copy)] pub struct HostDisk {{pub free_bytes:u64,pub floor_bytes:u64}}
        fn policy() -> &'static Value {{static NATIVE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!({json.dumps(str(lanes / "🧬️schema/🔣️.json"),ensure_ascii=False)})).unwrap());
        &NATIVE["definitions"]["UnitCache"]["const"]}}
        fn observe(dir:&Path,now:u64)->bool {{host_disk_in(dir,now).is_some()}}
        """
        functions = [exact(lane_code, fn) for fn in ("host_disk_of","host_disk_in")]
        deps=("serde_json",)
    else:
        text=(disk/"🦀️.rs").read_text()
        standalone = modules / "🏃️process"
        def literal(path):
            return json.dumps(str(path),ensure_ascii=False)
        imports = f"""use std::{{fs,io,path::{{Path,PathBuf}},sync::LazyLock}};
        use semio_framework_filesystem_workspace::Workspace;
        #[path={literal(standalone/"🧬️record-schema/🦀️.rs")}] mod session_store;
        static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!({literal(disk.parent/"🧹️disk-watermark/🧬️schema/🔣️.json")})).unwrap());
        static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!({literal(disk.parent/"🧹️disk-watermark/🔣️.json")})).unwrap());
        mod host_capacity {{use super::*; pub static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!({literal(standalone/"🏗️build/🌡️host-capacity/🧬️schema/🔣️.json")})).unwrap());}}
        static CLOCK: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        #[path={literal(standalone/"🏗️build/🏠️machine-state/🦀️.rs")}] mod machine_state_placement;
        static PHYSICAL_READS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        static WARDEN: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
        mod repo_cli {{
            pub mod host_capacity {{
                use super::super::*;
                pub fn directory(_: &dyn Fn(&str)->Option<String>)->Option<std::path::PathBuf> {{
                    WARDEN.get().cloned()
                }}
                pub fn warden_directory(dir:&Path)->std::path::PathBuf {{dir.to_path_buf()}}
            }}
            pub mod capacity_observation {{
                pub use crate::state_once as disk_state_once;
                pub fn cargo_host_room(workspace:&std::path::Path,machine:Option<&std::path::Path>,now:u64,cancelled:&dyn Fn()->bool)->Option<(u64,u64)> {{
                    use super::super::*;
                    assert_eq!(workspace, WARDEN.get().unwrap());
                    assert_eq!(machine, Some(workspace.ancestors().last().unwrap().join("redirected-state").as_path()));
                    assert_eq!(now, CLOCK.load(std::sync::atomic::Ordering::Relaxed));
                    PHYSICAL_READS.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
                    (!cancelled()).then_some((90,40))
                }}
            }}
        }}
        mod lanes {{
            use super::*;
            pub fn now_ms() -> u64 {{CLOCK.load(std::sync::atomic::Ordering::Relaxed)}}
            #[derive(Clone, Copy)] pub struct HostDisk {{pub free_bytes:u64,pub floor_bytes:u64}}
            pub fn policy() -> &'static Value {{
                static NATIVE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!({literal(lanes/"🧬️schema/🔣️.json")})).unwrap());
                &NATIVE["definitions"]["UnitCache"]["const"]
            }}
            {exact(lane_code,"host_disk_of")}
        }}
        fn observe(dir:&Path,now:u64)->bool {{
            CLOCK.store(now,std::sync::atomic::Ordering::Relaxed);
            if WARDEN.get().is_none() {{WARDEN.set(dir.to_path_buf()).unwrap();}}
            use std::sync::atomic::Ordering::Relaxed;
            std::env::set_var("SEMIO_MACHINE_STATE_DIRECTORY",dir.ancestors().last().unwrap().join("redirected-state"));
            let published = published_host_disk().is_some_and(|sample| (sample.free_bytes,sample.floor_bytes)==(25,30));
            PHYSICAL_READS.store(0,Relaxed);
            let room = host_disk(dir,&||false).map(|sample|(sample.free_bytes,sample.floor_bytes));
            assert_eq!(room,Some(if published {{(25,30)}} else {{(90,40)}}));
            assert_eq!(PHYSICAL_READS.load(Relaxed),usize::from(!published));
            if !published {{ assert!(host_disk(dir,&||true).is_none()); }}
            published
        }}
        """
        # number is deliberately one line in the production module.
        number=next(line for line in text.splitlines() if line.startswith("fn number("))
        functions=[number]+[exact(text, fn) for fn in ("freshness","read_limit","read_state_once","state_once")]
        session=Path(sys.argv[7]).resolve(strict=True)
        functions.extend(exact((session/"🦀️.rs").read_text(), name) for name in ("published_host_disk", "host_disk"))
        test_source=(disk/"🧪️tests/admission.rs").read_text()
        test=exact(test_source,"one_disk_publication_read_enforces_the_cargo_admission_contract")
        functions.append(test.replace('"cargo-publication.json"',literal(disk/"🧪️tests/cargo-publication.json")))
        imports+=f'fn fixture()->Value {{serde_json::from_str(include_str!({literal(disk/"🧪️tests/admission.json")})).unwrap()}}\n'
        shell=shell.replace("    let dir = ", "    one_disk_publication_read_enforces_the_cargo_admission_contract();\n    let dir = ",1)
        physical=(disk/"physical.rs").read_text()
        imports+=f"""
        #[path={literal(disk/"kernel.rs")}] mod kernel;
        mod semio_framework_repo_cas_status {{
            pub struct DiskAdmissionPartition {{pub mount:String,pub total_bytes:u64,pub free_bytes:u64}}
        }}
        mod physical {{
            use super::*;
            use kernel::{{Volume, Rule, hard_bytes}};
            use semio_framework_repo_cas_status::DiskAdmissionPartition;
            {exact(physical,"host_volume")}
            {exact(physical,"host_room")}
            {exact(physical,"rule")}
            {exact(physical,"limiting_volume")}
            {exact(physical,"hard_mark")}
        }}
        """
        test=exact(test_source,"cargo_host_room_measures_every_required_root")
        functions.append(test.replace('"cargo-host-room.json"',literal(disk/"🧪️tests/cargo-host-room.json")))
        preflight = '    cargo_host_room_measures_every_required_root();' + chr(10)
        preflight += '    println!("Native Cargo host room matched four neutral cases");' + chr(10)
        shell=shell.replace("    let dir = ", preflight + "    let dir = ",1)
        env["SEMIO_TEST_ARTIFACT_DIR"]=temporary

        deps=("serde_json","semio_framework_filesystem_workspace")
    driver.write_text(imports+"\n".join(functions)+"\n"+shell.removeprefix("//! \n"))
    env.update(PUBLICATION_CASES=str(disk/"🧪️tests/cargo-publication.json"),
               WATERMARK_BASE=str(disk/"🧪️tests/admission.json"))
    subprocess.run([*flags, "--edition=2021", "-Adead_code",
                    *[flag for name in deps for flag in links[name]], driver, "-o", program],
                   cwd=repo, env=env, check=True, timeout=60)
    subprocess.run([program, work], cwd=repo, env=env, check=True, timeout=20)
