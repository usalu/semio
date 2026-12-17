from pathlib import Path
import subprocess

ticket = Path(__file__).resolve().parent
base = ticket / "🗑️generated/n1/debug/build"
libs = ticket / "🗑️generated/effect-current"
out = ticket / "🗑️generated/activation-custody"
rustc = subprocess.check_output(["rustup", "which", "--toolchain", "nightly-2026-07-20", "rustc"], text=True).strip()
files = [path for path in base.rglob("*") if path.suffix in (".rmeta", ".rlib", ".dylib")]
dirs = sorted({path.parent for path in files})
serde = next(path for path in files if path.name == "libserde_json-f02f1cc8e28e2438.rmeta")
def extern(name, path):
    return ["--extern", f"{name}={path}", "--extern", f"{name}={path.with_suffix('.rlib')}"]
command = [rustc, "-Awarnings", "--edition=2021", "--crate-name", "activation_custody_test", "--test", str(out / "test.rs"), "-o", str(out / "test"), "-L", f"dependency={libs}"]
command += extern("semio_framework_value_control_contract", libs / "libsemio_framework_value_control_contract.rmeta")
command += extern("serde_json", serde)
for path in dirs:
    command += ["-L", f"dependency={path}"]
subprocess.run(command, check=True)
subprocess.run([str(out / "test"), "activation_", "--test-threads=1"], check=True)
