"""🔗 Replay the final WASI link from the ticket's completed codegen."""

import shlex
import subprocess
import sys
from pathlib import Path


run_id, scheduler_argument = sys.argv[1:]
if not run_id.replace("-", "").isalnum():
    raise SystemExit("Expected an owned repository run identifier")

workspace = Path.cwd()
generated = Path(__file__).parent.resolve() / "🗑️generated"
compiler_log = workspace / ".cache" / "f" / "runs" / run_id / "output.log"
prefix = "     Running `"
crate = "semio_hub_remodel_component"
commands = [
    line.removeprefix(prefix).removesuffix("`")
    for line in compiler_log.read_text(encoding="utf-8").splitlines()
    if line.startswith(prefix) and f"--crate-name {crate} " in line
]
if len(commands) != 1:
    raise SystemExit("Expected one final component compiler invocation")

command = shlex.split(commands[0])
scheduler = Path(scheduler_argument).resolve(strict=True)
if Path(command[0]).resolve(strict=True) != scheduler or "-Zno-link" not in command:
    raise SystemExit("Expected the native scheduler and the no-link compiler option")
if "wasm32-wasip2" not in command or "cdylib" not in command:
    raise SystemExit("Expected the final WASI component unit")

output_directory = Path(command[command.index("--out-dir") + 1]).resolve(strict=True)
if not any(output_directory.is_relative_to(generated / name) for name in ("prototype-build", "prototype-local-build")):
    raise SystemExit("Expected a final output directory owned by this ticket")
source = [
    word for word in command
    if word.startswith("🧩️compositions/📸️remodel/🧩️component/") and word.endswith(".rs")
]
records = list(output_directory.glob("*.rlink"))
if len(source) != 1 or len(records) != 1 or records[0].is_symlink():
    raise SystemExit("Expected the component source and one retained link record")

command[command.index(source[0])] = str(records[0])
command[command.index("-Zno-link")] = "-Zlink-only"
result = subprocess.run(command, cwd=workspace / "🌎️hub", check=False)
if result.returncode:
    raise SystemExit(result.returncode)

component = output_directory / f"{crate}.wasm"
with component.open("rb") as artifact:
    if artifact.read(8) != bytes.fromhex("0061736d0d000100"):
        raise SystemExit("The split linker did not produce a WebAssembly component")
print(component)
