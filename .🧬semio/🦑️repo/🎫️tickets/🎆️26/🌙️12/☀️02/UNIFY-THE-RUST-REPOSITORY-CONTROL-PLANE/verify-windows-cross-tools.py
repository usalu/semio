"""🧪 Exercise the Windows cross-tool pair against native LLVM output."""
import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

sys.dont_write_bytecode = True

from windows_cross_tools import configure_windows_cross_tools, verify_coff_archive

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
fixture = json.loads((ticket / "windows-cross-archive-cases.json").read_text())
target = fixture["target"]
suffix = target.replace("-", "_")
environment = {f"AR_{target}": "/usr/bin/ar"}
configure_windows_cross_tools(environment, generated)
ar = Path(environment[f"AR_{suffix}"])
cc = Path(environment[f"CC_{suffix}"])
assert cc.parent == ar.parent and environment[f"AR_{target}"] == str(ar)
assert environment["CARGO_TARGET_" + suffix.upper() + "_LINKER"] == str(cc)
with TemporaryDirectory(prefix="wct-", dir=generated) as work:
    for case in fixture["cases"]:
        archive = Path(work) / (case["name"] + ".a")
        objects = []
        if case["machine"]:
            output = archive.with_suffix(".o")
            compiler = cc.with_name(case["machine"] + "-w64-mingw32-clang")
            subprocess.run([compiler, "-x", "c", "-", "-c", "-o", output],
                           input="int witness(void) { return 7; }", text=True, check=True, timeout=10)
            objects = [output]
        subprocess.run([ar, "crs", archive, *objects], check=True, timeout=10)
        try:
            verify_coff_archive(ar, archive)
            accepted = True
        except ValueError:
            accepted = False
        assert accepted == case["accepted"], case
        print(json.dumps({"case": case["name"], "accepted": accepted}))
