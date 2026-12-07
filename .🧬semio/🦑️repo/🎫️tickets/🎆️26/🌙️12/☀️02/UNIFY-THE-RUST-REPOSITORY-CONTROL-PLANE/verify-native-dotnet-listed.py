'''🔷 Qualify the public .NET listed SDK verifier through its actual process and grant.'''
from hashlib import sha256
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
proof, fixture, generated, root, state_alias, host, toolchains = (
    runtime[key] for key in ("proof", "fixture", "generated", "root", "state_alias", "host", "toolchains")
)
pin = toolchains["dotnet"]["sdk"]
assets = json.loads((root / runtime["bootstrap"]).read_bytes())["definitions"]["Pins"]["const"]["assets"]
installer = next(row["sha256"] for row in assets if row["tool"] == "dotnet-install")
marker, probe = runtime["marker"], runtime["probe"]


def install(binary, label, sdk=pin, mode="normal"):
    binary.parent.mkdir(parents=True, exist_ok=True)
    body = f'''#!/bin/sh
[ "$#" = 1 ] && [ "$1" = --list-sdks ] || exit 78
printf '%s|%s|%s\\n' {shlex.quote(label)} "$SEMIO_HOST_CAPACITY_GRANT" "$SEMIO_HOST_CAPACITY_PLAN" >> "$SEMIO_VERSION_PROBE_CALLS"
'''
    if mode == "slow":
        body += 'printf "%s\\n" "$$" > "$SEMIO_VERSION_PROBE_PID"\nwhile :; do /bin/sleep 1; done\n'
    else:
        body += f"printf '%s\\n' '10.0.300 [/sdk]' {shlex.quote(sdk + ' [/sdk]')} '7.1.403 [/sdk]'\n"
        if mode == "failed":
            body += "exit 7\n"
    binary.write_text(body)
    binary.chmod(0o755)
    return binary


def assert_native(observed, expected):
    assert observed.returncode == expected and marker in observed.stderr and b"door.runtime" not in observed.stderr, (
        observed.returncode, observed.stdout, observed.stderr[-5000:]
    )


def controls():
    cases = []
    with tempfile.TemporaryDirectory(prefix="dn-", dir=generated) as scratch:
        scratch = Path(scratch)
        store = scratch / "state"
        store.mkdir()
        state_alias.symlink_to(store, target_is_directory=True)
        try:
            dep = store / "b/d/m"
            dep.mkdir(parents=True)
            (dep / "j").symlink_to((root / "node_modules").resolve().parent.parent, target_is_directory=True)
            managed = state_alias / "b/t/m/native/dotnet" / pin / (host + "-" + installer[:16]) / "dotnet"
            for locale in ("en", "de"):
                gate, env, calls, _ = proof["prepare"](scratch / locale, locale)
                home = Path(env["HOME"])
                env["DOTNET_ROOT"] = str(scratch / locale / "explicit")
                env["SEMIO_TOOL_DOTNET"] = env["SEMIO_TOOL_GO"]
                preferred = install(Path(env["DOTNET_ROOT"]) / "dotnet", "explicit")
                user = install(home / ".dotnet/dotnet", "home")
                ambient = install(Path(env["SEMIO_TOOL_GO"]).with_name("dotnet"), "path")
                install(managed, "managed")
                receipt = managed.with_name(".toolchain.json")
                receipt.write_text(json.dumps({
                    "owner": "workspace:native-tools", "identity": f"dotnet:{pin}:{host}:{installer}",
                    "files": {"dotnet": sha256(managed.read_bytes()).hexdigest()},
                }))
                for label, choice in (("managed", managed), ("explicit", preferred), ("home", user), ("path", ambient)):
                    observed = proof["run"](locale, env, "dotnet")
                    assert_native(observed, 0)
                    assert probe in observed.stderr and str(choice).encode() in observed.stdout
                    assert proof["details"](calls)[-1][0] == label
                    fixture.check_clean(gate, env)
                    choice.unlink()
                receipt.unlink()
                observed = proof["run"](locale, env, "dotnet")
                assert_native(observed, 1)
                assert probe not in observed.stderr
                install(ambient, "different", pin + "0")
                observed = proof["run"](locale, env, "dotnet")
                assert_native(observed, 1)
                assert probe in observed.stderr and str(ambient).encode() in observed.stdout
                install(ambient, "failed", mode="failed")
                observed = proof["run"](locale, env, "dotnet")
                assert_native(observed, 1)
                assert b"status 7" in observed.stdout
                fixture.check_clean(gate, env)
                cases.append({"locale": locale, "locatorOrder": ["managed", "explicit", "home", "path"], "missingDiffersFailed": [1, 1, 1]})

            gate, env, calls, pid_file = proof["prepare"](scratch / "cancel", "en")
            install(Path(env["HOME"]) / ".dotnet/dotnet", "slow", mode="slow")
            child = subprocess.Popen(proof["command"]("en", "dotnet", "uv"), cwd=root, env=env,
                                     stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            try:
                until = time.monotonic() + 35
                while (not pid_file.exists() or not pid_file.stat().st_size) and child.poll() is None and time.monotonic() < until:
                    time.sleep(.025)
                sdk_pid = int(pid_file.read_text())
                grant, = (json.loads(path.read_bytes()) for path in (gate / "grants").glob("*.json"))
                assert grant["operation"] == "command" and grant["jobs"] == 1 and grant["pid"] == child.pid, grant
                child.send_signal(signal.SIGINT)
                stdout, stderr = child.communicate(timeout=10)
                assert child.returncode == 130 and not stdout and marker in stderr and b"door.runtime" not in stderr
                assert [tool for tool, _, _ in proof["details"](calls)] == ["slow"]
                try:
                    os.kill(sdk_pid, 0)
                except ProcessLookupError:
                    pass
                else:
                    raise AssertionError(f"Unreaped SDK process {sdk_pid}")
                fixture.check_clean(gate, env)
                cases.append({"locale": "en", "signal": "SIGINT", "exit": 130})
            finally:
                if child.poll() is None:
                    child.kill()
                    child.communicate(timeout=5)
        finally:
            state_alias.unlink()
    print(json.dumps(cases, indent=2))


if __name__ == "__main__":
    if "--installed" in sys.argv[4:] or "--installed-native" in sys.argv[4:]:
        runtime["installed"]("--installed-native" in sys.argv[4:], "--shared-retained" in sys.argv[4:], ("dotnet",))
    else:
        controls()
