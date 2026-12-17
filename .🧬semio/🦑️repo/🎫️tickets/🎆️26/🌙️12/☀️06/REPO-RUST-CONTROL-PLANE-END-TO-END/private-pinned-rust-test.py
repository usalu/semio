"""🧪 Checks pinned driver selection against portable compiler custody cases."""

import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
from unittest.mock import patch

import private_pinned_rust as rust


ticket = Path(__file__).resolve().parent
fixture = ticket / "private-pinned-rust-vectors.json"
oracle = r"""
const fs = require("node:fs");
const rows = JSON.parse(fs.readFileSync(process.argv[1]));
const layout = /^toolchains\/nightly-\d{4}-\d{2}-\d{2}-((?:aarch64|x86_64)-apple-darwin)\/lib\/rustlib\/\1\/lib$/;
console.log(JSON.stringify(rows.map(row =>
    layout.exec(row.path)?.[1] === row.host && row.reported === "same" &&
    row.version.endsWith("-nightly") && /^\w+-[a-f0-9]{16}$/.test(row.unit) && !row.alias)));
"""
cases = json.loads(fixture.read_text())
expected = json.loads(subprocess.check_output(["node", "-e", oracle, str(fixture)], text=True))
assert expected == [case["accepted"] for case in cases]
with TemporaryDirectory(prefix="rust-fixture-", dir=ticket / "🗑️generated") as directory:
    for row in cases:
        root = Path(directory).resolve() / row["id"]
        library = root / row["path"]
        library.mkdir(parents=True)
        toolchain = library.parents[3]
        rustc, linker = toolchain / "bin/rustc", library.parent / "bin/rust-lld"
        for path in (rustc, linker):
            path.parent.mkdir(parents=True)
            path.touch(mode=0o700)
        unit = library / ("lib" + row["unit"] + ".rlib")
        if row.get("alias"):
            unit.symlink_to(linker)
        else:
            unit.touch()
        observed = [
            str(library if row["reported"] == "same" else root / "other") + "\n",
            f"host: {row['host']}\nrelease: {row['version']}\n",
        ]
        with patch.object(rust, "check_output", side_effect=observed) as probe, patch.object(rust, "run") as process:
            try:
                used_linker, compile_driver = rust.pinned_driver_compiler(
                    {"toolchain": str(library), "system": [row["unit"]]}, {"SDKROOT": "selected"}
                )
            except RuntimeError:
                assert not row["accepted"], row["id"]
                process.assert_not_called()
                continue
            assert row["accepted"] and used_linker == linker, row["id"]
            assert [call.args[0] for call in probe.call_args_list] == [
                [rustc, "--print", "target-libdir"], [rustc, "--version", "--verbose"],
            ]
            command = ["repo", "tools", "exec", "--light", "rustc", "--", "--test"]
            compile_driver(command, check=True)
            process.assert_called_once_with([rustc, "--sysroot", toolchain, "--test"],
                                            env={"SDKROOT": "selected"}, check=True)
            rustc.write_text("changed")
            try:
                compile_driver(command, check=True)
            except RuntimeError:
                assert process.call_count == 1
            else:
                raise AssertionError("Replaced compiler accepted")

if len(sys.argv) == 2:
    retained = json.loads(Path(sys.argv[1]).read_text())
    linker, _ = rust.pinned_driver_compiler(retained, {})
    print("Physical retained toolchain and exact target library report passed", linker)
elif len(sys.argv) != 1:
    raise SystemExit("Expected one optional retained evidence path")
print(f"{len(cases)} portable pinned-toolchain cases agree with Node")
