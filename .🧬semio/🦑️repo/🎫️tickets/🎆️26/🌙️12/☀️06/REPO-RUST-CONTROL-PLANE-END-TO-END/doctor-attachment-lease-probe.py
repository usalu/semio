"""🔬 Link the production doctor repair functions with cached lease and workspace archives."""
from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile

ROOT = Path.cwd()
TICKET = Path(__file__).parent
LIBRARY = ROOT / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
DOCTOR = LIBRARY / "🏗️build/🩺️doctor"
PROBES = DOCTOR / "🔎️probes"
BUDGET = LIBRARY / "⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json"
TESTS = PROBES / "💾️storage/🧪️tests"
NAMES = ("semio_framework_process_lease_transaction", "semio_framework_filesystem_workspace",
         "semio_framework_io_ordered_json")
RUSTC = ["repo", "tools", "exec", "--tool=semio", "--light", "--language=en", "rustc", "--"]


def text(path):
    return path.read_text(encoding="utf-8")


def part(source, start, end):
    return source[source.index(start):source.index(end)]


def library_path(images, name):
    matching = images.glob(f"{name.replace('_', '-')}/*/out/lib{name}-*.rmeta")
    choices = sorted(path for path in matching if path.stem.rsplit("-", 1)[1] == path.parent.parent.name)
    selected, = [path for path in choices if path.with_suffix(".rlib").is_file()]
    return selected


def main():
    release = Path(sys.argv[1]).resolve(strict=True)
    metadata = {name: library_path(release, name) for name in NAMES}
    directories = {path.parent for path in metadata.values()}
    available = {path.stem.removeprefix("lib"): path.parent
                 for path in release.glob("*/*/out/*.rmeta")}
    for path in metadata.values():
        manifest = json.loads(text(path.with_suffix(".rmeta.semio-deps")))
        directories.update(available[name] for name, _ in manifest["dependencies"] if name in available)

    core = text(DOCTOR / "🦀️.rs")
    code = text(PROBES / "🦀️.rs")
    tests = text(TESTS / "🦀️.rs")
    token = lambda path: json.dumps(str(path), ensure_ascii=False)
    test_code = part(tests, "#[test]\nfn the_attachment_writer", '#[cfg(target_os = "macos")]')
    test_code = test_code.replace('include_str!("🔣️attachment-lease.json")',
                                  "include_str!(" + token(TESTS / "🔣️attachment-lease.json") + ")")
    wrapper = """
use std::{fs, path::{Path, PathBuf}, sync::{Arc, LazyLock, Mutex}};
use semio_framework_io_ordered_json::Json;
use semio_framework_filesystem_workspace::Workspace;
use semio_framework_process_lease_transaction::{LeaseReadTransaction, LeaseTransactionError, LeaseWriteTransaction};

struct Ctx { root: PathBuf, cancelled: Arc<dyn Fn()->bool+Send+Sync>, progress: Arc<dyn Fn(&str)+Send+Sync>, images: Arc<dyn DiskImages> }
struct RepairRun { removed: u64, bytes: u64, status: Option<&'static str>, reason: Option<String> }

trait DiskImages: Send + Sync {
    fn available(&self)->bool;
    fn inventory(&self, stop: &(dyn Fn()->bool+Sync))->Result<Json,String>;
    fn detach(&self, image:&str, device:&str, force:bool, stop:&(dyn Fn()->bool+Sync))->Result<(),String>;
    fn attach(&self, image:&str, mount:&str, stop:&(dyn Fn()->bool+Sync))->Result<(),String>;
}

mod ports {
    use super::Json;
    pub fn platform()->&'static str { "darwin" }
    pub fn attached(_: &Json,_: &str)->Option<(Vec<String>,String)> { None }
    pub fn now()->u128 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() }
}

mod machine_state {
    use std::path::{Path,PathBuf};
    pub fn path<'a>(root:&Path, segments:impl IntoIterator<Item=&'a str>,_:&dyn Fn(&str)->Option<String>)->PathBuf {
        segments.into_iter().fold(root.to_path_buf(), |path, segment| path.join(segment))
    }
}

fn read_storage(ctx:&Ctx)->Json {
    ctx.images.inventory(&||false).unwrap();
    Json::obj().with("partitions", Json::Arr(BUDGET.g("partitions").entries().iter()
        .filter(|(_, row)| partition_directory(&ctx.root, row.g("directory").s()).join("fixed.dmg").is_file())
        .map(|(id,_)| Json::obj().with("id", Json::str(id)).with("state", Json::str("detached")).with("image", Json::str("ok"))).collect()))
}
"""
    definitions = part(core, "static NULL:", "fn load(")
    budget = f"static BUDGET: LazyLock<Json> = LazyLock::new(|| Json::parse(include_str!({token(BUDGET)})).unwrap());\n"
    body = (part(code, "fn env(", "\nfn f(") + "\n"
            + part(code, "fn cancelled(", "\nfn seconds(") + "\n"
            + part(code, "fn entry(", "\nfn partition(")
            + part(code, "fn image_plan(", "\nfn repair_grow("))
    support = part(tests, "fn fresh(", "\nfn finding_ids(")

    with tempfile.TemporaryDirectory(dir=TICKET / "🗑️generated", prefix="dal-") as directory:
        target = Path(directory)
        probe = target / "probe.rs"
        probe.write_text(wrapper + definitions + budget + body + support + test_code, encoding="utf-8")
        binary = target / ("probe.exe" if os.name == "nt" else "probe")
        args = [*RUSTC, "--edition=2021", "--test", "-Adead_code", probe, "-o", binary]
        args += [f"-Ldependency={path}" for path in sorted(directories)]
        args += [f"--extern={name}={kind}" for name, path in metadata.items()
                 for kind in (path, path.with_suffix(".rlib"))]
        environment = os.environ.copy()
        if sys.platform == "darwin":
            linker, sdk = (Path(arg).resolve(strict=True) for arg in sys.argv[2:4])
            environment["SDKROOT"] = str(sdk)
            args += ["-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={linker}",
                     f"-Lnative={sdk / 'usr/lib'}"]
        subprocess.run(args, check=True, env=environment)
        subprocess.run([binary, "--nocapture"], check=True)


if __name__ == "__main__":
    main()
