"""🧰 Compare the ordinary no-operand tool verification command on two installed frontends."""
from pathlib import Path
import json
import signal
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True
from verify_admitted_go_support import fixture

ticket = Path(__file__).resolve().parent
routes = ticket / "🗑️generated/routes"
table = json.loads(next(fixture.root.glob("🧰️framework/*products/*repo/*modules/*library/*build/*tool-setup/🔣️.json")).read_bytes())
platform = "win32" if sys.platform == "win32" else sys.platform
rows = {row["id"]: row for row in table["tools"]}
expected = [tool for tool in table["groups"]["all"] if platform in rows[tool].get("platforms", [platform])]
with tempfile.TemporaryDirectory(prefix="default-tools-", dir=routes) as directory:
    native_outcomes = {}
    for binary, native in ((fixture.candidate, True), (fixture.predecessor, False)):
        for locale in ("en", "de"):
            label = "candidate" if native else "baseline"
            gate, env = fixture.prepare(Path(directory) / (locale + label), locale, native)
            env.pop("SEMIO_RUNTIME", None)
            cmd = [binary, "--repo", fixture.root, "--lang=" + locale, "tools", "verify"]
            with subprocess.Popen(cmd, cwd=fixture.root, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as proc:
                try:
                    stdout, stderr = proc.communicate(timeout=240)
                except subprocess.TimeoutExpired:
                    proc.send_signal(signal.SIGINT)
                    stdout, stderr = proc.communicate(timeout=15)
                    raise RuntimeError(f"{locale} {label} timed out, exit {proc.returncode}")
            for suffix, data in [("output", stdout), ("phases", stderr)]:
                (routes / f"default-tools-{locale}-{label}-{suffix}.log").write_bytes(data)
            if native:
                fixture.check_clean(gate, env)
            names = [line.split()[0].decode() for line in stdout.splitlines() if line.split() and line.split()[0].decode() in rows]
            assert names == expected, (locale, label, names, expected)
            assert (b"tools.verify.native-version.served" in stderr) == native, (locale, label)
            result = (proc.returncode, stdout.splitlines()[:-1])
            if native:
                native_outcomes[locale] = result
                print(locale, len(expected), "native rows verified", flush=True)
            else:
                assert result == native_outcomes[locale], f"{locale} outcomes differ"
                print(locale, len(expected), "ordered public rows matched", flush=True)
