from pathlib import Path
import json
import re
import subprocess
import sys
import tempfile

engine = next(Path("✏️s").glob("🔌*/🪺*/⚙*"))
packages = {}
for path in engine.glob("*/📦*/🦀*/Cargo.toml"):
    text = path.read_text()
    name = re.search(r'^name = "([^"]+)"', text, re.M).group(1).replace("-", "_")
    source = path.parent / re.search(r'^path = "([^"]+)"', text, re.M).group(1)
    packages[name] = source

generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
rustc = ["rustup", "run", "stable", "rustc", "--edition=2021", "-C", "opt-level=1"]
try:
    with tempfile.TemporaryDirectory(dir=generated) as work:
        directory = Path(work)
        externs = ["-L", f"dependency={directory}"]
        prefix = "semio_s_plugin_nest_"
        for name, cfg in [("foundation", []), ("geometry", ["--cfg", 'feature="sabotage"'])]:
            crate = prefix + name
            unit = directory / f"lib{crate}.rlib"
            subprocess.run(rustc + ["--crate-type=rlib", "--crate-name", crate, *externs, *cfg, str(packages[crate]), "-o", str(unit)], check=True)
            externs.extend(["--extern", f"{crate}={unit}"])
        crate = prefix + "planar"
        source = packages[crate].resolve()
        unit = directory / f"lib{crate}.rlib"
        subprocess.run(rustc + ["--crate-type=rlib", "--crate-name", crate, *externs, str(source), "-o", str(unit)], check=True)
        externs.extend(["--extern", f"{crate}={unit}"])
        tests = next(source.parent.glob("🧪*/🔬*/🦀*"))
        driver = directory / "checks.rs"
        driver.write_text(f"use {crate}::*;" + chr(10) + f"#[path = {json.dumps(str(tests), ensure_ascii=False)}]" + chr(10) + "mod checks;" + chr(10))
        test = directory / "planar_engine"
        subprocess.run(rustc + ["--test", *externs, str(driver), "-o", str(test)], check=True)
        subprocess.run([str(test), *sys.argv[1:]], check=True)
finally:
    if not any(generated.iterdir()):
        generated.rmdir()
