"""🧪 Run the exact native runtime selection tests with the locked serde artifacts."""
import json
import os
from pathlib import Path
import subprocess

source = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🧰️direct-tool-spawn/native.rs").resolve()
directory = Path(__file__).resolve().parent / "🗑️generated/adoption-smoke"
assert (directory / "libserde_json.rlib").is_file(), "Run adoption-transport-probe.py first"
text = source.read_text()
begin = text.index("fn runtime_commands")
end = text.index("fn valid", begin)
test_directory = source.parent / "🧪️tests"
entry = directory / "tool-spawn-runtime.rs"
command = (source.parent / "⌨️command/🦀️.rs").read_text()
options_start = command.index("#[derive(Clone, Copy, Default)]")
options_end = command.index("/// 📍️", options_start)
mode_start = text.index("pub enum Command")
mode_end = text.index("/// 📜️", mode_start)
mounted = text[begin:end] + command[options_start:options_end] + text[mode_start:mode_end]
for module, file in (("runtime_tests", "native_runtime.rs"), ("route_tests", "native_prune_route.rs")):
    mounted += "#[cfg(test)]\n#[path = " + json.dumps(str(test_directory / file), ensure_ascii=False) + f"]\nmod {module};\n"
entry.write_text(mounted)
toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
linker = toolchain / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
binary = directory / "tool-spawn-runtime"
env = {**os.environ, "SDKROOT": "/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk"}
subprocess.run([str(toolchain / "bin/rustc"), "-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={linker}", "--edition=2021", "--crate-name", "native_runtime_selection", "--test",
                "--extern", f"serde_json={directory / 'libserde_json.rlib'}", "-L", str(directory), str(entry), "-o", str(binary)], env=env, check=True)
raise SystemExit(subprocess.run([str(binary)], env=env).returncode)
