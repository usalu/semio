'''🏗️ Qualifies the native managed release version routes and process custody.'''
import json
import os
from pathlib import Path
import runpy
import shlex
import signal
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True
ticket = Path(__file__).resolve().parent
runtime = runpy.run_path(str(ticket / "verify-native-runtime-versions.py"))
proof, fixture, generated, root, state_alias, host, marker, probe = (
    runtime[key] for key in ("proof", "fixture", "generated", "root", "state_alias", "host", "marker", "probe")
)
tool = "wasm-opt" if "--binaryen" in sys.argv[4:] else "bazel"
row = next(row for row in proof["table"]["tools"] if row["id"] == tool)
release = json.loads((root / row["pin"]["file"]).read_bytes())["definitions"]["Release"]["const"]
version = release["version"]
distribution = next(row for row in release.get("distributions", release.get("platforms"))
                    if row["platform"] + "-" + row.get("arch", row.get("architecture")) == host)
digest = distribution["sha256"]
parts = ("binaryen", version, f"{host}-{digest}", "bin", tool) if tool == "wasm-opt" else ("bazel", "bin", digest[:16], tool)
prefix = "wasm-opt version_" if tool == "wasm-opt" else "bazel "


def install(binary, label, content, status=0):
    binary.parent.mkdir(parents=True, exist_ok=True)
    body = f"""#!/bin/sh
[ "$#" = 1 ] && [ "$1" = --version ] || exit 78
printf '%s|%s|%s\\n' {shlex.quote(label)} "$SEMIO_HOST_CAPACITY_GRANT" "$SEMIO_HOST_CAPACITY_PLAN" >> "$SEMIO_VERSION_PROBE_CALLS"
{content}
exit {status}
"""
    binary.write_text(body)
    binary.chmod(0o755)
    return binary


def verify(env, locale, status, ran=True):
    result = proof["run"](locale, env, tool)
    assert result.returncode == int(status != "ok") and marker in result.stderr and b"door.runtime" not in result.stderr, (
        result.returncode, result.stdout, result.stderr[-5000:]
    )
    assert (probe in result.stderr) == ran, result.stderr[-5000:]
    expected = proof["table"]["messages"]["texts"][status][locale].encode()
    line = next(line for line in result.stdout.splitlines() if line.startswith(tool.encode() + b" "))
    assert expected in line, (expected, line)
    return result.stdout


def controls():
    checked = []
    with tempfile.TemporaryDirectory(prefix="bz-", dir=generated) as scratch:
        scratch = Path(scratch)
        scoped = scratch / "state"
        scoped.mkdir()
        state_alias.symlink_to(scoped, target_is_directory=True)
        try:
            dependency = scoped / "b/d/m"
            dependency.mkdir(parents=True)
            (dependency / "j").symlink_to((root / "node_modules").resolve().parent.parent, target_is_directory=True)
            prepared = (state_alias / "b/t/m").joinpath(*parts)
            for locale in ("en", "de"):
                gate, env, calls, _ = proof["prepare"](scratch / locale, locale)
                decoy_content = f"printf '%s\\n' '{prefix}99.0.0'"
                override = install(scratch / locale / "other" / tool, "override", decoy_content)
                ambient = Path(env["SEMIO_TOOL_GO"]).with_name(tool)
                install(ambient, "ambient", decoy_content)
                env["SEMIO_TOOL_" + tool.upper().replace("-", "_")] = str(override)
                verify(env, locale, "missing", False)
                assert not calls.exists()
                stream = " >&2" if locale == "de" else ""
                install(prepared, "prepared", f"printf '%s\\n' '{prefix}{version}'{stream}")
                assert str(prepared).encode() in verify(env, locale, "ok")
                different = "129" if tool == "wasm-opt" else "0.1.2"
                install(prepared, "different", f"printf '%s\\n' '{prefix}{different}'")
                assert different.encode() in verify(env, locale, "differs")
                install(prepared, "malformed", "printf '%s\\n' 'unknown build 99.0.0'")
                assert b"99.0.0" not in verify(env, locale, "failed")
                install(prepared, "failed", f"printf '%s\\n' '{prefix}{version}'", 7)
                assert b"status 7" in verify(env, locale, "failed")
                receipts = proof["details"](calls)
                assert [label for label, _, _ in receipts] == ["prepared", "different", "malformed", "failed"]
                assert all(grant and plan["jobs"] == 1 for _, grant, plan in receipts)
                fixture.check_clean(gate, env)
                prepared.unlink()
                checked.append({"locale": locale, "observed": ["missing","matching","different","malformed","failed"]})

            gate, env, calls, pid_file = proof["prepare"](scratch / "cancel", "en")
            install(prepared, "slow", 'printf "%s\\n" "$$" > "$SEMIO_VERSION_PROBE_PID"\nwhile :; do /bin/sleep 1; done')
            child = subprocess.Popen(proof["command"]("en", tool), cwd=root, env=env,
                                     stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            try:
                until = time.monotonic() + 35
                while (not pid_file.exists() or not pid_file.stat().st_size) and child.poll() is None and time.monotonic() < until:
                    time.sleep(.025)
                pid = int(pid_file.read_text())
                grant, = (json.loads(path.read_bytes()) for path in (gate / "grants").glob("*.json"))
                assert grant["operation"] == "command" and grant["jobs"] == 1 and grant["pid"] == child.pid, grant
                child.send_signal(signal.SIGINT)
                stdout, stderr = child.communicate(timeout=10)
                assert child.returncode == 130 and not stdout and marker in stderr and b"door.runtime" not in stderr
                assert [tool for tool, _, _ in proof["details"](calls)] == ["slow"]
                try:
                    os.kill(pid, 0)
                except ProcessLookupError:
                    pass
                else:
                    raise AssertionError(f"Unreaped {tool} process {pid}")
                fixture.check_clean(gate, env)
                checked.append({"locale": "en", "signal": "SIGINT", "exit": 130})
            finally:
                if child.poll() is None:
                    child.kill()
                    child.communicate(timeout=5)
        finally:
            state_alias.unlink()
    print(json.dumps(checked, indent=2))


if __name__ == "__main__":
    if "--installed-native" in sys.argv[4:]:
        runtime["installed"](True, False, (tool,))
    else:
        controls()
