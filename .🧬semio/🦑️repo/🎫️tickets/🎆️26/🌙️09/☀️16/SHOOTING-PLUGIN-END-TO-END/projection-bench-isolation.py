"""⏱️ Runs the projection benchmarks without cargo: the crate and its bench with plain rustc, then Bun."""
from pathlib import Path
import json, subprocess, sys
root = Path(__file__).resolve()
root = next(parent for parent in root.parents if (parent / "AGENTS.md").is_file())
out = Path(__file__).resolve().parent / "🗑️generated" / "speed"
out.mkdir(parents=True, exist_ok=True)
engine = next(root.glob("🧰️framework/🛍️products/💻️os/🔨️modules/*renderer/*engine"))
projection = next(engine.glob("*elements/*IconRenderHost/*projection"))
cache = root / ".cache/b/r/m/u/l/qda194f/prototype/build"
rustc = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
def extern(alias, package, pin):
    path = next(c for c in (cache / package).glob("*/out/*.rlib") if c.stem.endswith(pin))
    return [f"--extern={alias}={file}" for file in (path.with_suffix(".rmeta"), path)]
links = [f"-Ldependency={p}" for p in cache.glob("*/*/out")]
externs = [*extern("serde", "serde", "4558227e332c5bb6"), *extern("serde_json", "serde_json", "fa07930f4a5b4cc5")]
library = out / "libsemio_renderer_projected_linework.rlib"
subprocess.run([rustc, "--edition=2021", "-C", "opt-level=3", "--crate-type=rlib", "--crate-name=semio_renderer_projected_linework", *links, *externs, projection / "🦀️.rs", "-o", library], check=True, stderr=subprocess.DEVNULL)
subprocess.run([rustc, "--edition=2021", "-C", "opt-level=3", "--crate-name=projection", *links, *externs, f"--extern=semio_renderer_projected_linework={library}", projection / "⏱️bench/🦀️.rs", "-o", out / "projection-bench"], check=True)
subprocess.run([out / "projection-bench"], check=True)
sys.exit(subprocess.run(["repo", "--language=en", "tools", "exec", "--light", "bun", "--", str(projection / "⏱️bench/🟦️.ts")], stdin=subprocess.DEVNULL).returncode)
