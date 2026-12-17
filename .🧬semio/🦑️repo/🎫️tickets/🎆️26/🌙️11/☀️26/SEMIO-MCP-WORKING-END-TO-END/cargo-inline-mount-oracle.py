import json
import os
import pathlib
import subprocess
import sys
import tempfile


fixture = json.loads(pathlib.Path(sys.argv[1]).read_text())["inlineCurrentDirectory"]
with tempfile.TemporaryDirectory(dir=sys.argv[2]) as temporary:
    root = pathlib.Path(temporary)
    paths = {
        "modules/package/Cargo.toml": fixture["manifest"],
        "modules/dsl/entry.rs": fixture["source"],
        "modules/dsl/family/leaf.rs": fixture["leaf"],
    }
    for name, source in paths.items():
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(source)
    dependencies = root / "crate.d"
    subprocess.run(
        ["repo", "tools", "exec", "--light", "rustc", "--", "--crate-type=lib",
         f"--emit=dep-info={dependencies}", str(root / "modules/dsl/entry.rs")],
        check=True,
        env={**os.environ, "SEMIO_MACHINE_STATE_DIRECTORY": sys.argv[3]},
    )
    files = dependencies.read_text().splitlines()[0].split(": ", 1)[1].split()
    actual = sorted({str(pathlib.Path(file).parent.relative_to(root)) for file in files})
    assert actual == fixture["roots"], actual
    print(json.dumps(actual))
