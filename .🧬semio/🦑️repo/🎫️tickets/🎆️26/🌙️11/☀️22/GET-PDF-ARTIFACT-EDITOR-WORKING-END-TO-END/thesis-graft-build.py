"""🧰 Build the thesis planner probe from a warmed native Cargo lane."""

import os
from pathlib import Path
import re
import shlex
import subprocess
import sys

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
lane = generated / "native-target" / "lane-0" / "b" / "debug" / "build"
links = generated / "thesis-graft-deps"
links.mkdir(exist_ok=True)
for pattern in ("*/*/out/*.rlib", "*/*/out/*.rmeta", "*/*/out/*.dylib", "*/*/out/*.so"):
    for library in lane.glob(pattern):
        link = links / library.name
        if not link.exists():
            link.symlink_to(library)

def latest(name):
    return max(links.glob(f"lib{name}-*.rlib"), key=lambda library: library.stat().st_mtime)

root = Path.cwd()
rustc = os.environ.get("SEMIO_FALLBACK_RUSTC") or next(
    root.glob(".cache/b/t/m/r/*/toolchains/nightly-2026-07-20-*/bin/rustc")
)
command = [str(rustc), "--edition=2021", "-C", "debuginfo=0", "-Z", "threads=1", "-L", f"dependency={links}"]
if "--cargo-paths" in sys.argv[1:]:
    log = (generated / "large-refresh.log").read_text()
    line = re.findall(r"process didn't exit successfully: `([^`]+)`", log)[-1]
    cargo_args = shlex.split(line)
    for index, word in enumerate(cargo_args):
        if word == "-L":
            command.extend(cargo_args[index : index + 2])
for name in ("semio_framework_value", "semio_s_artifact_stdio_pdf_native_save", "semio_s_artifact_stdio_pdf_page_editor"):
    library = latest(name)
    command += ["--extern", f"{name}={library.with_suffix('.rmeta')}", "--extern", f"{name}={library}"]
extra = []
if "--trace" in sys.argv[1:]:
    source = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/💾️native-save/🧷️increment.rs"
    increment = source.read_text()
    increment = re.sub(
        r"map_err\(\|_\| Compact::Page\)",
        r'map_err(|error| { eprintln!("page planner error at {}: {error:?}", line!()); Compact::Page })',
        increment,
    )
    increment = increment.replace(
        "return Err(Compact::Page)",
        'return Err({ eprintln!("page planner refusal at {}", line!()); Compact::Page })',
    ).replace(
        "settled.ok_or(Compact::Page)?",
        'settled.ok_or_else(|| { eprintln!("page planner never settled at {}", line!()); Compact::Page })?',
    )
    (generated / "thesis-graft-increment.rs").write_text(increment)
    extra = ["--cfg", "graft_trace"]
args = generated / "thesis-graft-rustc.args"
args.write_text("\n".join([*command[1:], *extra, str(ticket / "thesis-graft.rs"), "-o", str(generated / "thesis-graft")]))
subprocess.run([command[0], "@" + str(args)], check=True)
