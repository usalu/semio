'''🧪 Qualifies the public Cargo-installed tool version family and child ownership.'''
import os
from pathlib import Path
import re
import runpy
import shlex
import signal
import subprocess
import sys
import tempfile
import time
import json

sys.dont_write_bytecode = True
ticket = Path(__file__).resolve().parent
runtime = runpy.run_path(str(ticket / "verify-native-runtime-versions.py"))
proof, fixture, generated, root, state_alias, marker, probe = (
    runtime[key] for key in ("proof", "fixture", "generated", "root", "state_alias", "marker", "probe")
)
tools = ("wasm-pack", "wasm-bindgen", "trunk")
rows = {row["id"]: row for row in proof["table"]["tools"] if row["id"] in tools}
versions = {tool: row["pin"].get("value") or re.search(
    row["pin"]["pattern"], (root / row["pin"]["file"]).read_bytes().decode(), re.MULTILINE).group(1)
    for tool, row in rows.items()}


def install(directory, tool, placement, version=None, slow=False):
    directory.mkdir(parents=True, exist_ok=True)
    file = directory / tool
    label = shlex.quote(f"{tool}:{placement}")
    content = f"""#!/bin/sh
[ "$#" = 1 ] && [ "$1" = --version ] || exit 78
printf '%s|%s|%s\\n' {label} "$SEMIO_HOST_CAPACITY_GRANT" "$SEMIO_HOST_CAPACITY_PLAN" >> "$SEMIO_VERSION_PROBE_CALLS"
"""
    if slow:
        content += 'printf "%s\\n" "$$" > "$SEMIO_VERSION_PROBE_PID"\nwhile :; do /bin/sleep 1; done\n'
    else:
        content += f"printf '%s\\n' {shlex.quote(tool + ' ' + (version or versions[tool]))}\n"
    file.write_text(content)
    file.chmod(0o755)
    return file


def verify(env, locale, options, status, observations):
    result = proof["run"](locale, env, *options)
    assert result.returncode == status and marker in result.stderr and b"door.runtime" not in result.stderr, (
        result.returncode, result.stdout, result.stderr[-5000:]
    )
    assert result.stderr.count(probe) == observations, result.stderr[-5000:]
    return result.stdout


def controls():
    checked = []
    with tempfile.TemporaryDirectory(prefix="cv-", dir=generated) as scratch:
        scratch = Path(scratch)
        scoped = scratch / "state"
        scoped.mkdir()
        state_alias.symlink_to(scoped, target_is_directory=True)
        try:
            dependency = scoped / "b/d/m"
            dependency.mkdir(parents=True)
            (dependency / "j").symlink_to((root / "node_modules").resolve().parent.parent, target_is_directory=True)
            managed = state_alias / "b/r/m/cargo/home/bin"
            ordered = ("trunk", "wasm-bindgen", "wasm-pack")
            for locale in ("en", "de"):
                gate, env, calls, _ = proof["prepare"](scratch / locale, locale)
                home = Path(env["HOME"]) / ".cargo/bin"
                ambient = Path(env["SEMIO_TOOL_GO"]).parent
                for tool in tools:
                    decoy = install(scratch / locale / "other", tool, "override", "0.0.0")
                    env["SEMIO_TOOL_" + tool.upper().replace("-", "_")] = str(decoy)
                    install(ambient, tool, "path")
                    install(home, tool, "home")
                    install(managed, tool, "managed")
                for placement, directory in (("managed", managed), ("home", home), ("path", ambient)):
                    output = verify(env, locale, ordered, 0, len(tools))
                    assert [line.split()[0].decode() for line in output.splitlines()[1:-2]] == list(ordered)
                    assert all(str(directory / tool).encode() in output for tool in tools), (placement, output)
                    receipt = proof["details"](calls)[-len(tools):]
                    assert [label for label, _, _ in receipt] == [f"{tool}:{placement}" for tool in ordered]
                    assert len({grant for _, grant, _ in receipt if grant}) == len(tools)
                    assert all(plan["jobs"] == 1 for _, _, plan in receipt)
                    fixture.check_clean(gate, env)
                    for tool in tools:
                        (directory / tool).unlink()
                verify(env, locale, ordered, 1, 0)
                drift = install(managed, "wasm-bindgen", "drift", "0.1.1")
                output = verify(env, locale, ("wasm-bindgen",), 1, 1)
                assert b"0.1.1" in output and versions["wasm-bindgen"].encode() in output
                drift.unlink()
                fixture.check_clean(gate, env)
                checked.append({"locale": locale, "locatorOrder": ["managed","home","path"], "order": ordered})

            gate, env, calls, pid_file = proof["prepare"](scratch / "cancel", "en")
            install(managed, "trunk", "slow", slow=True)
            child = subprocess.Popen(proof["command"]("en", "trunk"), cwd=root, env=env,
                                     stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            try:
                until = time.monotonic() + 35
                while (not pid_file.exists() or not pid_file.stat().st_size) and child.poll() is None and time.monotonic() < until:
                    time.sleep(.025)
                pid = int(pid_file.read_text())
                grant, = (json.loads(path.read_bytes()) for path in (gate / "grants").glob("*.json"))
                assert grant["operation"] == "tool-query" and grant["reservedMegabytes"] == 512 and grant["pid"] == child.pid, grant
                child.send_signal(signal.SIGINT)
                stdout, stderr = child.communicate(timeout=10)
                assert child.returncode == 130 and not stdout and marker in stderr and b"door.runtime" not in stderr
                assert [tool for tool, _, _ in proof["details"](calls)] == ["trunk:slow"]
                try:
                    os.kill(pid, 0)
                except ProcessLookupError:
                    pass
                else:
                    raise AssertionError(f"Unreaped Cargo-installed tool {pid}")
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
        runtime["installed"](True, False, tools)
    else:
        controls()
