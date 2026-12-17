"""🧾 Compile the actual cache custody and status modules using one live release's emitted dependency closure."""
import json
import os
from pathlib import Path
import stat
import subprocess
import sys
import tempfile
import tomllib

ticket = Path(__file__).parent.resolve()
compiler, sdk, producer, lane = (Path(arg).resolve(strict=True) for arg in sys.argv[1:5])
workspace = Path.cwd()
rows = {}
profiles = {}
needle = '{"reason":"compiler-artifact"'
decoder = json.JSONDecoder()
with producer.open(encoding="utf-8", errors="replace") as log:
    for line in log:
        if needle not in line:
            continue
        row, _ = decoder.raw_decode(line[line.index(needle):])
        for rendered in row["filenames"]:
            path = Path(rendered)
            suffix = path.suffix
            if suffix not in (".rlib", ".rmeta", ".dylib", ".so", ".dll") or not path.is_relative_to(lane):
                continue
            assert path.stem.startswith("lib") or suffix == ".dll", path
            stem = path.stem.removeprefix("lib")
            entry = rows.setdefault(stem, {})
            profiles[stem] = row["profile"]["opt_level"]
            assert suffix not in entry or entry[suffix] == path, (stem, suffix)
            entry[suffix] = path

base = workspace / "🧰️framework/🛍️products/🦑️repo/🔨️modules/" / "📚️library"
custody = base / "⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🔒️custody"
status = base / "🏗️build/🧹️cache-gc/📋️status/🎬️tasks"
custody_name = "semio_framework_repo_cache_custody"
status_name = "semio_framework_repo_task_cache_status"
parts = {}

def registration(name, profile=None):
    choices = [(stem, mapping) for stem, mapping in rows.items()
               if stem.rpartition("-")[0] == name and ".rmeta" in mapping and ".rlib" in mapping
               and (profile is None or profiles.get(stem) == profile)]
    if len(choices) != 1:
        raise SystemExit(f"waiting for unique emitted {name}: {len(choices)}")
    stem, mapping = choices[0]
    return stem, mapping

def stamp(path):
    facts = path.lstat()
    assert stat.S_ISREG(facts.st_mode) and not path.is_symlink() and path.resolve(strict=True) == path, path
    return (facts.st_dev, facts.st_ino, facts.st_size, facts.st_mtime_ns, facts.st_ctime_ns)

def pinned(path):
    before = stamp(path)
    assert parts.setdefault(path, before) == before, path
    return path

target_lib = Path(subprocess.check_output([compiler, "--print", "target-libdir"], text=True).strip())
emitted = {}
macros = {}
for stem, mapping in rows.items():
    name = stem.rpartition("-")[0]
    if ".rmeta" in mapping:
        receipt = mapping[".rmeta"].with_suffix(".rmeta.semio-deps")
        if receipt.is_file():
            observed = json.loads(receipt.read_bytes())
            emitted.setdefault((name, observed["svh"]), []).append(mapping)
    else:
        macros.setdefault(name, []).append(mapping)

def closure(mapping):
    metadata = pinned(mapping[".rmeta"])
    sidecar = pinned(metadata.with_suffix(".rmeta.semio-deps"))
    data = json.loads(sidecar.read_bytes())
    assert data["version"] == 1
    selected = {}
    directories = set()
    for stem, svh in data["dependencies"]:
        name = stem.rpartition("-")[0]
        if any((target_lib / f"lib{stem}{kind}").is_file() for kind in (".rmeta", ".rlib", ".dylib")):
            continue
        matches = emitted.get((name, svh)) or macros.get(name, [])
        assert len(matches) == 1, (stem, svh, [list(m.values()) for m in matches])
        paths = matches[0]
        metadata = paths.get(".rmeta")
        if metadata:
            observed = json.loads(pinned(metadata.with_suffix(".rmeta.semio-deps")).read_bytes())
            assert observed["svh"] == svh, stem
        for path in paths.values():
            directories.add(pinned(path).parent)
        selected[stem] = paths
    return selected, directories

def dependencies(path):
    data = tomllib.loads((path / "📦️packages/🦀️rust/Cargo.toml").read_text())
    target = data.get("target", {}).get('cfg(target_os = "macos")', {})
    return tuple(name.replace("-", "_") for name in dict.fromkeys(data["dependencies"] | target.get("dependencies", {})))

def arguments(path, closed, overrides):
    links = []
    for name in dependencies(path):
        if name in overrides:
            links += [f"--extern={name}={entry}" for entry in overrides[name]]
            continue
        matches = {tuple(sorted(artifacts.items())) for stem, artifacts in closed.items() if stem.rpartition("-")[0] == name}
        assert len(matches) == 1, (name, len(matches))
        libraries = dict(next(iter(matches)))
        assert ".rmeta" in libraries and ".rlib" in libraries, name
        links += [f"--extern={name}={pinned(libraries[kind])}" for kind in (".rmeta", ".rlib")]
    return links

def paths(directories):
    return ["-Ldependency=" + str(directory) for directory in sorted(directories)]

custody_stem, before_custody = registration(custody_name)
old_custody, custody_search = closure(before_custody)
old_status, status_search = {}, set()
switches = set(sys.argv[5:])
assert switches <= {"--ready", "--fixed-profile"}
if "--fixed-profile" in switches:
    for name in dependencies(status):
        if name == custody_name:
            continue
        stem, direct = registration(name, "3")
        transitive, search = closure(direct)
        old_status.update(transitive)
        old_status[stem] = direct
        status_search.update(search)
        status_search.update(pinned(path).parent for path in direct.values())
else:
    _, before_status = registration(status_name)
    old_status, status_search = closure(before_status)
    assert custody_stem in old_status
if "--ready" in switches:
    print(f"emitted dependency closure ready with {len(parts)} files")
    raise SystemExit(0)
linker = target_lib.parent / "bin/rust-lld"

with tempfile.TemporaryDirectory(prefix="rc-", dir=ticket / "🗑️generated") as temporary:
    private = Path(temporary)
    aliases = private / "d"
    aliases.mkdir()
    all_dependencies = dict(old_status)
    for stem, artifacts in old_custody.items():
        assert all_dependencies.setdefault(stem, artifacts) == artifacts, stem
    for stem, artifacts in all_dependencies.items():
        for kind, path in artifacts.items():
            (aliases / f"lib{stem}{kind}").symlink_to(path)
    custody_search = {aliases}
    status_search = {aliases}
    env = {**os.environ, "SDKROOT": str(sdk), "TMPDIR": temporary, "TMP": temporary, "TEMP": temporary}
    link = ["-Zunstable-options", "-Clinker-flavor=darwin-lld", "-Clinker=" + str(linker)]
    base_options = [compiler, "--edition=2021", "-Cdebuginfo=0", "-Copt-level=0", "-Cmetadata=receipt"]
    prefix = private / f"lib{custody_name}"
    subprocess.run(base_options + ["--crate-name", custody_name, "--crate-type=rlib",
                  f"--emit=metadata={prefix.with_suffix('.rmeta')},link={prefix.with_suffix('.rlib')}",
                  custody / "🦀️.rs", *paths(custody_search), *arguments(custody, old_custody, {})],
                  check=True, env=env)
    linked_custody = [prefix.with_suffix(kind) for kind in (".rmeta", ".rlib")]
    executable = private / "status"
    input_source = status / "🦀️.rs"
    subprocess.run(base_options + ["--crate-name", status_name, "--test", input_source, "-o", executable,
                  *paths(status_search | custody_search | {private}),
                  *arguments(status, old_status, {custody_name: linked_custody}), *link], check=True, env=env)
    subprocess.run([executable], check=True, env=env)
    harness = private / "read.rs"
    escaped = json.dumps(str(input_source), ensure_ascii=False)
    harness.write_text(f'''#[allow(dead_code)]
#[path = {escaped}]
mod task_status;

fn main() {{
    let mut argv = std::env::args().skip(1);
    let root = std::path::PathBuf::from(argv.next().unwrap());
    let budget = std::path::PathBuf::from(argv.next().unwrap());
    let args: Vec<_> = argv.collect();
    let result = task_status::read(&args, &root, &budget, &|name| std::env::var_os(name), &|| false,
        &|phase| eprintln!("status observer phase {{phase}}"), &|_| {{}});
    let Some(bytes) = result else {{
        use semio_framework_repo_cache_custody as custody;
        let progress = |phase: &str| eprintln!("direct observer phase {{phase}}");
        let probe = custody::observe_settled_repository_products(&budget, custody::GraphStoreBackend::Mounted,
            std::time::Instant::now() + std::time::Duration::from_secs(3), &|| false, &progress, |products| products.recheck(&|| false));
        eprintln!("direct settled Products result {{probe:?}}");
        std::process::exit(75);
    }};
    std::io::Write::write_all(&mut std::io::stdout().lock(), &bytes).unwrap();
}}
''')
    executable = private / "read"
    subprocess.run(base_options + [harness, "-o", executable, *paths(status_search | custody_search | {private}),
                  *arguments(status, old_status, {custody_name: linked_custody}), *link], check=True, env=env)
    cli = ["cache", "status", "--tool=semio", "--tasks", "--json"]
    probes = (("@semio-tech/repo-launcher-go:test:prototype", "4db45b6bd796865042b04c91cefef21fc9dfa0dd80f8e6db2b31dceeac51040a", "matched"),
              ("fixture:wrong-task", "4db45b6bd796865042b04c91cefef21fc9dfa0dd80f8e6db2b31dceeac51040a", "missing"),
              ("fixture:absent", "0" * 64, "missing"))
    for task, key, expected in probes:
        observed = subprocess.check_output([executable, workspace, workspace / ".cache/b", *cli,
                                            "--action-key=" + key, "--task=" + task], env=env)
        report = {"version": 1, "tool": "semio", "task": task, "key": key, "status": expected}
        assert observed == (json.dumps(report, indent=2) + "\n").encode(), observed
    task, key, expected = probes[0]
    inherited = [word for word in cli if word != "--tool=semio"]
    observed = subprocess.check_output([executable, workspace, workspace / ".cache/b", *inherited,
                                        "--action-key=" + key, "--task=" + task], env={**env, "SEMIO_BUILD_TOOL": "semio"})
    report = {"version":1,"tool":"semio","task":task,"key":key,"status":expected}
    assert observed == (json.dumps(report, indent=2) + "\n").encode(), observed
    area = workspace / ".cache/b/p/m/semio/actions"
    def usage():
        groups = [[], []]
        for group, directory in zip(groups, (area / "ac", area / "cas")):
            for path in directory.rglob("*"):
                observed = path.lstat()
                if stat.S_ISREG(observed.st_mode):
                    group.append((path, observed.st_ino, observed.st_size, observed.st_mtime_ns))
                else:
                    assert stat.S_ISDIR(observed.st_mode), path
        return [sorted(group) for group in groups]
    before = usage()
    observed = subprocess.check_output([executable, workspace, workspace / ".cache/b", *cli], env=env)
    assert usage() == before, "Products inventory changed while comparing the usage projection"
    expected = {"version":1,"tool":"semio","available":True,"directory":str(area),
                "entries":len(before[0]),"bytes":sum(record[2] for group in before for record in group)}
    assert observed == (json.dumps(expected, indent=2) + "\n").encode(), observed
    print(f"Native custody and status laws and {len(probes)+1} exact Products reads matched, with {len(parts)} emitted archive members.")
    print(f"Aggregate Products usage matched the independent Python inventory ({expected['entries']} entries).")

assert all(stamp(path) == facts for path, facts in parts.items())
