"""🧪 Exercise the current Rust partition probe against the retained compiler dependencies."""
from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile

source, lane, rustc, sdk = (Path(arg).resolve(strict=True) for arg in sys.argv[1:])
crate = "semio-framework-repo-doctor"
libraries = sorted((lane / crate).glob("*/out/libsemio_framework_repo_doctor-*.rlib"))
verified = [lib for lib in libraries if lib.with_suffix(".rmeta").is_file() and lib.with_suffix(".rmeta.semio-deps").is_file()]
library = max(verified, key=lambda lib: (lib.stat().st_mtime_ns, lib.name))
print(f"Using retained doctor dependency {library.name}", flush=True)
search = ["-Ldependency=" + str(path) for path in sorted(lane.glob("*/*/out")) if path.is_dir()]
externs = [
    word for item in (library, library.with_suffix(".rmeta"))
    for word in ("--extern", "semio_framework_repo_doctor=" + str(item))
]
target = Path(subprocess.check_output([rustc, "--print", "target-libdir"], text=True).strip())
linker = target.parent / "bin/rust-lld"
assert linker.is_file()
generated = Path(__file__).parent / "🗑️generated"
with tempfile.TemporaryDirectory(dir=generated, prefix="doctor-storage-") as directory:
    work = Path(directory)
    harness = work / "probe.rs"
    harness.write_text(
        "fn entry(path: &std::path::Path) -> Option<std::fs::Metadata> { std::fs::symlink_metadata(path).ok() }\n"
        "#[path = " + json.dumps(str(source), ensure_ascii=False) + "]\nmod storage;\n"
    )
    executable = work / "doctor-storage"
    env = {**os.environ, "SDKROOT": str(sdk), "SEMIO_TEST_ARTIFACT_DIR": str(work), "TMPDIR": str(work)}
    command = [
        rustc, "--test", "--edition=2021", "-Cdebuginfo=0", "-Zunstable-options", "-Clinker-flavor=darwin-lld",
        "-Clinker=" + str(linker), *search, *externs, harness, "-o", executable,
    ]
    for invocation in (command, [executable]):
        result = subprocess.run(invocation, env=env)
        if result.returncode:
            raise SystemExit(result.returncode)
