"""Link the live native mesh reach reader against authenticated retained dependencies."""

from hashlib import file_digest
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

compiler, sdk, capsule, module, output = (Path(arg).resolve() for arg in sys.argv[1:])
files = capsule / "files"
roster = json.loads((capsule / "evidence.json").read_bytes())["files"]
links = []
for name in ("serde", "serde_json"):
    archive, = files.glob(f"lib{name}-*.rlib")
    for path in (archive, archive.with_suffix(".rmeta")):
        with path.open("rb") as stream:
            assert not path.is_symlink() and file_digest(stream, "sha256").hexdigest() == roster[path.name]
        links.append(f"--extern={name}={path}")

with tempfile.TemporaryDirectory(prefix="native-mesh-link-", dir=output.parent) as scratch:
    source = Path(scratch) / "proof.rs"
    routing = module.parents[2] / "⌨️command/🚦️routing/🦀️.rs"
    source.write_text(
        "#[path = " + json.dumps(str(module), ensure_ascii=False) + "] mod mesh;\n"
        + "#[path = " + json.dumps(str(routing), ensure_ascii=False) + "] mod routing;\n"
        + """
#[test]
fn live_mesh_observation() {
    let started = std::time::Instant::now();
    let directory = mesh::directory(|name| std::env::var(name).ok()).unwrap();
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
    let rows = mesh::read(&directory, now).unwrap();
    println!("Native mesh reader observed {} origins in {} ms", rows.len(), started.elapsed().as_millis());
}
""",
        encoding="utf-8",
    )
    binary = Path(scratch) / output.name
    environment = dict(os.environ, SDKROOT=str(sdk), TMPDIR=scratch, TMP=scratch, TEMP=scratch)
    target_lib = Path(subprocess.check_output([compiler, "--print", "target-libdir"], text=True).strip())
    linker = target_lib.parent / "bin/rust-lld"
    subprocess.run(
        [compiler, "--edition=2021", "--test", source, "-o", binary, f"-Ldependency={files}", *links,
         "-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={linker}"],
        check=True, env=environment,
    )
    subprocess.run([binary, "--nocapture"], check=True, env=environment)
