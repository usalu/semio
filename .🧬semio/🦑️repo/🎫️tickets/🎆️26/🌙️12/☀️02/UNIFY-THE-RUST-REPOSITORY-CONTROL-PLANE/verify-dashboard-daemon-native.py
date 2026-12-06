"""🌀 Link the real daemon leaves with exact Cargo-fingerprinted cached dependencies."""

from functools import lru_cache
import hashlib
import json
from pathlib import Path
import subprocess
import sys
from time import monotonic

root, cache, out = map(Path, sys.argv[1:4])
plan = "--plan" in sys.argv[4:]
recover = "--recover" in sys.argv[4:]
lookup = [cache, *(Path(arg) for arg in sys.argv[4:] if not arg.startswith("--"))]
dashboard = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard"
dependencies = cache / "deps"
fingerprints = cache / ".fingerprint"
rustc = next(Path.home().glob(".rustup/toolchains/*/bin/rustc"))
artifacts = {}
records = {}
paths = {}
for profile in lookup:
    for record in (profile/".fingerprint").glob("*/lib-*"):
        if record.suffix or record.stat().st_size != 16:
            continue
        short_hash = record.parent.name.rsplit("-", 1)[1]
        basename = profile / "deps" / f"lib{record.name[4:]}-{short_hash}"
        value = int.from_bytes(bytes.fromhex(record.read_text()), "little")
        record_path = record.with_name(record.name + ".json")
        if record_path.is_file():
            records.setdefault(value, record_path)
            paths.setdefault(value,basename.name)
        for suffix in (".rlib", ".dylib", ".so"):
            artifact = basename.with_suffix(suffix)
            if artifact.is_file():
                artifacts.setdefault(value,artifact)
                break


@lru_cache
def usable(code):
    if code not in artifacts or code not in records:
        return False
    claims = json.loads(records[code].read_bytes())["deps"]
    return all(name == "build_script_build" or usable(child) for _,name,_,child in claims)


def pinned(package, retained=None):
    crate = package.replace("-", "_")
    candidates = [p for p in fingerprints.glob(f"{package}-*/lib-{crate}.json")
                  if (dependencies / f"lib{crate}-{p.parent.name.rsplit('-', 1)[1]}.rlib").is_file()]
    for path in sorted(candidates, key=lambda item: item.stat().st_mtime, reverse=True):
        if retained is not None and not retained.name.endswith(path.parent.name.rsplit("-", 1)[1] + ".rlib"):
            continue
        claims = json.loads(path.read_bytes())["deps"]
        links = [(name,code) for _,name,_,code in claims if name != "build_script_build"]
        if all(usable(code) for _,code in links):
            return {name:artifacts[code] for name,code in links}
    raise RuntimeError(f"No complete transitive physical Cargo dependency fingerprint for {package}")


def compiler(source, output, arguments, externs):
    command = [rustc, source, "--edition=2021", "-C", "debuginfo=0", "-C", "codegen-units=1",
               "-L", f"dependency={compiled_dependencies}", "-L", f"dependency={out}", "-o", output, *arguments]
    for name,file in externs.items():
        command.extend(["--extern", f"{name}={file}"])
    print(json.dumps({"source":str(source),"dependencies":{key:value.name for key,value in externs.items()}}),flush=True)
    if not plan:
        started = monotonic()
        subprocess.run(["/usr/bin/time", "-l", *command], check=True)
        print(json.dumps({"seconds":round(monotonic()-started,3),"sha256":hashlib.sha256(output.read_bytes()).hexdigest()}),flush=True)


def leaf(part, source, externs):
    package = "semio-framework-repo-dashboard-" + part
    crate = package.replace("-", "_")
    file = out / f"lib{crate}.rlib"
    compiler(source, file, ["--crate-name",crate,"--crate-type=rlib","-C","metadata=daemon-workspace-retirement"], externs)
    return file


wire_package = "semio-framework-repo-dashboard-wire"
daemon_package = "semio-framework-repo-dashboard-daemon"
compiled_dependencies = dependencies
workspace = "semio_framework_filesystem_workspace"
labels = "semio_framework_repo_dashboard_labels"
if not plan:
    out.mkdir(parents=True,exist_ok=True)

if recover:
    label_package = labels.replace("_","-")
    fleet_package = "semio-framework-repo-dashboard-fleet"
    readiness_package = "semio-framework-repo-fleet-readiness"
    expected = {
        daemon_package:"3b4bd1b7cdd4fd47",
        label_package:"c90bbd2c34664067",
        wire_package:"d8cf78b9814c7705",
        fleet_package:"8dc3aff18bb91dd6",
        readiness_package:"68fa07d68ff8fdb3",
    }
    owners = {"dashboard-wire":wire_package,"dashboard-fleet":fleet_package,"dashboard-labels":label_package}
    active = set()

    def claims(path):
        dependencies = json.loads(path.read_bytes())["deps"]
        return {name:code for _,name,_,code in dependencies if name != "build_script_build"}

    def recorded(package):
        stem = package.replace("-","_")
        return fingerprints / f"{package}-{expected[package]}" / f"lib-{stem}.json"

    def link_cached(code):
        if code not in active:
            if code not in artifacts:
                raise RuntimeError(f"No physical archive for {paths.get(code, code)}")
            active.add(code)
            for child in claims(records[code]).values():
                link_cached(child)
        return artifacts[code]

    retained = {}
    link_plans = {}
    for package in reversed(expected):
        links = {}
        for name,code in claims(recorded(package)).items():
            owner = name.replace("_","-")
            prior = retained.get(owners.get(owner,owner))
            links[name] = prior if prior is not None else link_cached(code)
        retained[package] = out / f"lib{package.replace('-','_')}.rlib"
        link_plans[package] = links

    daemon_dependencies = link_plans[daemon_package]
    wire_dependencies = link_plans[wire_package]
    label_deps = link_plans[label_package]
    wire_dependencies[workspace] = link_plans[readiness_package][workspace]

    compiled_dependencies = out / "deps"
    if not plan:
        compiled_dependencies.mkdir(exist_ok=True)
        for code in active:
            archive = artifacts[code]
            target = compiled_dependencies / archive.name
            if target.is_symlink() and target.resolve() == archive.resolve():
                continue
            target.symlink_to(archive)

    def recovery_leaf(package, source):
        crate = package.replace("-","_")
        compiler(source,retained[package],["--crate-name",crate,"--crate-type=rlib","-C","metadata=daemon-workspace-retirement"],link_plans[package])

    readiness = dashboard.parent / "📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/📐️observation/🦀️.rs"
    recovery_leaf("semio-framework-repo-fleet-readiness",readiness)
    recovery_leaf("semio-framework-repo-dashboard-fleet",dashboard/"📊️fleet/🦀️.rs")
else:
    daemon_dependencies = pinned(daemon_package)
    wire_dependencies = pinned(wire_package, daemon_dependencies["dashboard_wire"])
    label_deps = pinned(labels.replace("_","-"), daemon_dependencies["dashboard_labels"])
    wire_dependencies[workspace] = label_deps[workspace]
wire = leaf("wire",dashboard/"🌀️daemon/🧵️wire/🦀️.rs",wire_dependencies)
if recover:
    recovery_leaf(label_package,dashboard/"🖥️terminal/🌐️labels/🦀️.rs")
daemon_dependencies["dashboard_wire"] = wire
daemon = leaf("daemon",dashboard/"🌀️daemon/🦀️.rs",daemon_dependencies)
source = out / "native.rs"
if not plan:
    source.write_text(r'''fn main() -> std::io::Result<()> {
    use std::path::Path;
    use std::sync::atomic::AtomicBool;

    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    if arguments.len() != 4 || arguments[0] != "daemon" || arguments[2] != "--root" {
        return Err(std::io::Error::other("expected daemon serve|status --root PATH"));
    }
    let root = Path::new(&arguments[3]);
    match arguments[1].to_str() {
        Some("serve") => dashboard_daemon::lifecycle::serve(root, &AtomicBool::new(true)),
        Some("status") => {
            let language = std::env::var("SEMIO_LANGUAGE").map_err(std::io::Error::other)?;
            let locale = ui_locale::Locale::from_language_tag(&language).map_err(std::io::Error::other)?;
            print!("{}", dashboard_daemon::lifecycle::status(root, dashboard_labels::labels(locale)));
            Ok(())
        }
        _ => Err(std::io::Error::other("expected daemon serve or status")),
    }
}
''')
compiler(source,out/"semio",[],{
    "dashboard_daemon":daemon, "dashboard_labels":daemon_dependencies["dashboard_labels"],
    "ui_locale":label_deps["ui_locale"],
})
