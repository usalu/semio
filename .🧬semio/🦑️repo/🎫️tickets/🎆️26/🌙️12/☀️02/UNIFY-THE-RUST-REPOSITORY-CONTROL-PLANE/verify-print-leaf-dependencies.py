"""🧪 Exercise the Print leaf with exactly its declared Rust dependencies."""
import json
from pathlib import Path
import runpy
import subprocess
import sys
import tomllib

ticket = Path(__file__).resolve().parent
repo = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
leaf = repo / "🧰️framework/🛍️products/📓️print/🔨️modules/🖨️tectonic-template-compilation/🔧️toolchain"
manifest = leaf / "📦️packages/🦀️rust/Cargo.toml"
with manifest.open("rb") as stream:
    package = tomllib.load(stream)
names = {name.replace("-", "_") for name in package["dependencies"]}
helpers = runpy.run_path(str(ticket / "prepare-native-version-proof-frontend.py"))
cli_package = "semio-framework-repo-cli"
unit = helpers["load_unit"](cli_package, helpers["entry"], "lib-semio_framework_repo_cli")
deps = [dep for dep in unit["deps"] if dep[1] in names]
assert {dep[1] for dep in deps} == names
externs, _ = helpers["link_options"]({**unit, "deps": deps}, {}, cli_package)
out = Path(sys.argv[1]).resolve()
out.mkdir(parents=True, exist_ok=True)
entry = (manifest.parent / package["lib"]["path"]).resolve()
binary = out / ("print-laws.exe" if sys.platform == "win32" else "print-laws")
command = ["repo", "--lang=en", "tools", "exec", "--light", "rustc", "--",
    "--edition=" + package["package"]["edition"], "--crate-name", "semio_framework_print_tectonic_custody",
    "--test", "-C", "debuginfo=0", "-L", f"dependency={helpers['target'] / 'deps'}",
    *externs, str(entry), "-o", str(binary)]
print(json.dumps({"crate": package["package"]["name"], "dependencies": sorted(names)}), flush=True)
subprocess.run(command, cwd=repo, check=True, timeout=600)
subprocess.run([binary], cwd=repo, check=True, timeout=30)
