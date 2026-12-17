"""🧪 Run the exact scoped input renderer and physical pin without rebuilding the graph reader."""
from pathlib import Path
import os
import re
import subprocess
import sys
import tempfile

lane = Path(sys.argv[1]).resolve(strict=True)
graph = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph").resolve()
projection = graph / "🔍️projection"
assembly_root = projection / "🧩️assembly"
compiler = Path(os.environ["SEMIO_SCOPED_INPUTS_RUSTC"]).resolve(strict=True)
sdk = os.environ.get("SEMIO_SCOPED_INPUTS_MACOS_SDK")
def between(text, begin, end):
    return text[text.index(begin):text.index(end, text.index(begin) + len(begin))]
def archive(crate, suffix=None):
    rows = sorted(path for path in lane.glob(f"*/*/out/lib{crate}-*.rlib") if path.stem.endswith("-" + (suffix or path.parent.parent.name)))
    assert rows and (not suffix or len(rows) == 1), (crate, rows)
    return rows[0]

assembly = (assembly_root / "🦀️.rs").read_text()
sealed = (projection / "📇️sealed/🦀️.rs").read_text()
project = (assembly_root / "project_frame.rs").read_text()
current = (projection / "current.rs").read_text()
contract = between(assembly, "static GRAPH:", "static TAIL:").replace("../../../🧬️schema/🔣️.json", (graph.parent / "🧬️schema/🔣️.json").as_posix())
records = between(assembly, "#[derive(serde::Deserialize)]\n#[serde(deny_unknown_fields)]\nstruct Member", "/// 🔓️")
decoder = between(assembly, "fn record", "#[derive(serde::Deserialize)]")
portable = between(assembly, "pub(super) fn digest", "fn line")
member = between(project, "use super::", "pub(crate) fn render")
checks = between(sealed, "pub(super) fn validated_document", "pub(super) fn verify")
project_shape = current[current.index("pub(crate) fn planning_project"):].split("\n}\n", 1)[0] + "\n}\n"
harness = f"""
#![allow(dead_code)]
mod projection {{
    pub mod current {{
        #[derive(Copy, Clone, Debug, Eq, PartialEq)]
        pub enum HeadError {{ Unsupported, Corrupt, Cancelled }}
        {project_shape}
    }}
    pub mod sealed {{
        use semio_framework_schema_validator::{{parse_bounded_buffer,JsonBufferBounds,JsonValue,OwnedJsonSchemaValidator,SchemaError,ValidationControl}};
        {checks}
    }}
    pub mod assembly {{
        use super::sealed;
        use semio_framework_schema_validator::{{JsonValue, OwnedJsonSchemaValidator}};
        use serde_json::{{Value, value::RawValue}};
        use std::sync::LazyLock;
        {contract}
        {records}
        {decoder}
        {portable}
        mod project_frame {{
            {member}
        }}
        #[path = "{(assembly_root / "task_inputs.rs").as_posix()}"]
        mod task_inputs;
    }}
}}
"""

crate = "semio_framework_repo_task_model"
model = archive(crate)
meta = subprocess.run([compiler, "-Zls=root", model.with_suffix(".rmeta")], check=True, capture_output=True, text=True)
suffixes = dict(re.findall(r"^\d+ (\w+)-([a-f0-9]+) hash ", meta.stdout + "\n" + meta.stderr, re.MULTILINE))
deps = {crate: model}
for key in ("semio_framework_hash", "semio_framework_schema_validator", "serde", "serde_json"):
    deps[key] = archive(key, suffixes.get(key))

generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
try:
    with tempfile.TemporaryDirectory(prefix="scoped-renderer-", dir=generated) as work:
        scratch = Path(work).resolve()
        source = scratch / "unit.rs"
        exe = scratch / ("probe.exe" if os.name == "nt" else "probe")
        source.write_text(harness, encoding="utf-8")
        env = {**os.environ, "TMPDIR": str(scratch), "TMP": str(scratch), "TEMP": str(scratch),
               "SEMIO_SCOPED_INPUTS_PIN": str(Path(".cache/b/g/m/generations").resolve()),
               "SEMIO_SCOPED_INPUTS_REFERENCE": str(Path(sys.argv[2]).resolve())}
        flags = ["--test", "--edition=2021", str(source), "-o", str(exe)]
        flags += [f"--extern={key}={item}" for key, archive_path in deps.items() for item in (archive_path, archive_path.with_suffix(".rmeta"))]
        flags += ["-Ldependency=" + str(folder) for folder in sorted(lane.glob("*/*/out")) if folder.is_dir()]
        if sdk:
            env["SDKROOT"] = str(Path(sdk).resolve(strict=True))
            location = subprocess.run([compiler, "--print", "target-libdir"], capture_output=True, text=True, check=True)
            link = Path(location.stdout.splitlines()[-1]).parent / "bin/rust-lld"
            flags += ["-Zunstable-options", "-Clinker-flavor=darwin-lld", "-Clinker=" + str(link)]
        args = scratch / "args"
        args.write_text("\n".join(flags) + "\n", encoding="utf-8")
        subprocess.run([compiler, "@" + str(args)], check=True, env=env)
        raise SystemExit(subprocess.run([exe, "--include-ignored", "--nocapture"], check=False, env=env).returncode)
finally:
    try:
        generated.rmdir()
    except OSError:
        pass
