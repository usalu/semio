"""🦀 Compare the single-member ownership cases with real Cargo test harnesses."""
from pathlib import Path
import json, os, subprocess, tempfile
ticket = Path(__file__).resolve().parent
fixture, = Path.cwd().glob("🧰*/🛍*/🦑*/🔨*/📚*library/🏗*build/🔬*test-file/🧭*runner/🗂*workspace/🧪*tests/*fixtures/single-member.json")
data = json.loads(fixture.read_text())
with tempfile.TemporaryDirectory(prefix="c1-", dir=ticket/"🗑️generated") as d:
    root = Path(d)
    for name, source in data["files"].items():
        target = root/name
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(source)
    env = dict(os.environ, CARGO_TARGET_DIR=str(root/"out"), CARGO_INCREMENTAL="0", RUSTC_WRAPPER="", RUSTC_WORKSPACE_WRAPPER="")
    toolchain = Path.home()/".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
    env.update(RUSTC=str(toolchain/"rustc"))
    for features in ([],["--features","extra"]):
        run = subprocess.run([toolchain/"cargo","test","--manifest-path",str(root/"Cargo.toml"),*features,"--offline","--no-run","--message-format=json","-j1"],cwd=ticket.parents[7],capture_output=True,env=env,text=True)
        if run.returncode:
            raise RuntimeError(run.stdout[-1500:] + run.stderr[-2500:])
        found = {}
        for line in run.stdout.splitlines():
            if line.startswith("{"):
                row = json.loads(line)
                if row.get("executable") and row["profile"]["test"]:
                    names = subprocess.check_output([row["executable"],"--list"],text=True)
                    found[(row["target"]["kind"][0],row["target"]["name"])] = names
        for case in data["cases"]:
            source = data["files"][case["file"]]
            name = source.split("fn ")[1].split("(")[0]+": test"
            matching = [key for key, names in found.items() if name in names]
            expected = [(case["kind"],case["target"] or case["crate"])] if "crate" in case else []
            if features and case.get("refusal") == "runner.cargo-conditional":
                expected = [("test",case["targets"].split(":")[1])]
            assert matching == expected, (case,matching,expected)
    print(f"{len(data['cases'])} ownership cases agree with compiled Cargo harnesses in both feature configurations")
