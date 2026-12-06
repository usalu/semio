"""🐹 Qualifies the one-tool native public route against process and installation facts."""
import hashlib
import json
import os
from pathlib import Path
import platform
import signal
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True
from verify_admitted_go_support import fixture

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
root = fixture.root
state_alias = ticket / "gv"
toolchains = root / "🧰️framework/🔨️modules/🏃️process/🏗️build/🧰️toolchains/🔣️.json"
tool = json.loads(toolchains.read_bytes())["go"]["tool"]
architecture = {"arm64": "arm64", "aarch64": "arm64", "x86_64": "x64"}[platform.machine()]
host = {"darwin": "darwin", "linux": "linux"}[sys.platform] + "-" + architecture
distribution = next(row for row in tool["distributions"] if row["host"] == host)
version, digest = tool["version"], distribution["sha256"]
marker = b"tools.verify.native-version.served"
probe = b"tools.verify.native-version.probe"


def public(binary, locale):
    return [binary, "--repo", root, f"--lang={locale}", "tools", "verify", "go"]


def configure(scope, locale, marked, isolated=False):
    gate, env = fixture.prepare(scope, locale, marked)
    env.pop("SEMIO_RUNTIME", None)
    if not isolated:
        return gate, env
    env.update(SEMIO_MACHINE_STATE_DIRECTORY=str(state_alias), SEMIO_RUNTIME_CACHE=str(scope/"runtime"),
               SEMIO_RUNTIME_MIRROR="http://127.0.0.1:1", SEMIO_FLEET_FETCH="off",
               HOME=str(scope/"home"), XDG_CACHE_HOME=str(scope/"home"/"cache"),
               PATH=os.pathsep.join((str(scope/"decoy"), "/usr/bin", "/bin")), SEMIO_TOOL_GO=str(scope/"decoy"/"go"))
    (scope/"home").mkdir()
    decoy = scope/"decoy"/"go"
    decoy.parent.mkdir()
    decoy.write_text("#!/bin/sh\nexit 83\n")
    decoy.chmod(0o755)
    return gate, env


def run(binary, env, locale, deadline=45):
    started = time.monotonic()
    child = subprocess.Popen(public(binary, locale), env=env, cwd=root, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    try:
        out, err = child.communicate(timeout=deadline)
    except subprocess.TimeoutExpired:
        child.send_signal(signal.SIGINT)
        out, err = child.communicate(timeout=8)
        raise AssertionError((out, err[-6500:]))
    return child.returncode, out, err, round((time.monotonic() - started) * 1000, 1)


def install(home, body, corrupt=False):
    bin_dir = home / distribution["binaryDirectory"]
    bin_dir.mkdir(parents=True, exist_ok=True)
    executable = bin_dir/"go"
    executable.write_text("#!/bin/sh\n" + body)
    executable.chmod(0o755)
    formatter = bin_dir/"gofmt"
    formatter.write_text("#!/bin/sh\nexit 0\n")
    formatter.chmod(0o755)
    files = {path.relative_to(home).as_posix(): hashlib.sha256(path.read_bytes()).hexdigest() for path in (executable, formatter)}
    if corrupt:
        files[formatter.relative_to(home).as_posix()] = "0"*64
    (home/".toolchain.json").write_text(json.dumps({"owner":"workspace:native-tools","identity":f"go:{version}:{host}:{digest}","files":files}))
    return executable


def native_result(result, expected, state, expect_probe):
    code, out, err, duration = result
    assert (code, marker in err, probe in err, b"door.runtime" in err) == (expected, True, expect_probe, False), (state,code,out,err[-6000:])
    return {"case":state,"exit":code,"elapsedMs":duration,"output":out.decode(),"probe":expect_probe}


def main():
    results = []
    with tempfile.TemporaryDirectory(prefix="gv-", dir=generated) as scratch:
        scratch = Path(scratch)
        scoped = scratch/"state"
        scoped.mkdir()
        state_alias.symlink_to(scoped, target_is_directory=True)
        try:
            dependency = scoped/"b/d/m"
            dependency.mkdir(parents=True)
            (dependency/"j").symlink_to((root/"node_modules").resolve().parent.parent, target_is_directory=True)
            home = state_alias/"b/t/m/native/go"/version/(host+"-"+digest[:16])
            version_line = f"go version go{version} "
            bytes_fixture = f"printf '{version_line}'; /usr/bin/head -c {{}} /dev/zero | /usr/bin/tr '\\000' x\n"
            for index, (name, body, expected, found) in enumerate((
                ("missing", None, 1, None),
                ("match", f"printf 'go version go{version} fixture Größe\\n' >&2\n", 0, version),
                ("mismatch", "printf 'go version go0.1.2 fixture\\n'\n", 1, "0.1.2"),
                ("malformed", "printf 'not a version\\n'\n", 1, None),
                ("nonzero", "printf 'local diagnostic\\n' >&2\nexit 7\n", 1, "exited with status 7 signal null"),
                ("signal", "kill -TERM $$\n", 1, "signal SIGTERM"),
                ("exact-bytes", bytes_fixture.format(65536 - len(version_line)), 0, version),
                ("extra-byte", bytes_fixture.format(65537 - len(version_line)), 1, "Owned data capture output limit exceeded"),
                ("exact-lines", f"printf '{version_line}\\n'; "+'i=1; while [ "$i" -lt 256 ]; do printf "x\\n"; i=$((i + 1)); done\n', 0, version),
                ("overflow", "i=0; while [ \"$i\" -lt 257 ]; do printf 'x\\n'; i=$((i + 1)); done\n", 1, "Owned data capture output limit exceeded"),
                ("bad-gofmt-receipt", f"printf 'go version go{version} fixture\\n'\n", 1, None),
            )):
                locale = "de" if index % 2 else "en"
                gate, env = configure(scratch/name, locale, True, True)
                attempted = body is not None and name != "bad-gofmt-receipt"
                if body is not None:
                    install(home, body, corrupt=not attempted)
                result = run(fixture.candidate, env, locale)
                row = native_result(result, expected, name, attempted)
                if found is not None:
                    assert found in row["output"], row
                assert row["output"].splitlines()[-1] == ("Laufzeit: natives Repo" if locale == "de" else "Runtime: native Repo"), row
                fixture.check_clean(gate, env)
                results.append(row)

            gate, env = configure(scratch/"cancel", "en", True, True)
            running = scratch/"child"
            env["SEMIO_VERIFY_GO_TEST_CHILD"] = str(running)
            install(home, 'printf "%s" "$$" > "$SEMIO_VERIFY_GO_TEST_CHILD"\nwhile :; do /bin/sleep 1; done\n')
            child = subprocess.Popen(public(fixture.candidate, "en"), env=env, cwd=root, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            try:
                until = time.monotonic() + 30
                while not running.exists() and child.poll() is None and time.monotonic() < until:
                    time.sleep(.025)
                assert running.is_file(), child.poll()
                holder = fixture.owned_go(gate)
                child_pid = int(running.read_text())
                child.send_signal(signal.SIGINT)
                out, err = child.communicate(timeout=12)
                row = native_result((child.returncode,out,err,None), 130, "cancel", True)
                assert not out
                try:
                    os.kill(child_pid, 0)
                except ProcessLookupError:
                    pass
                else:
                    raise AssertionError(f"Go fixture survives cancellation: {child_pid}")
                assert holder["pid"] == child.pid, holder
                fixture.check_clean(gate, env)
                results.append(row)
            finally:
                if child.poll() is None:
                    child.kill()
                    child.communicate(timeout=5)

            gate, env = configure(scratch/"inherited", "de", True, True)
            install(home, f"printf 'go version go{version} fixture\\n'\n")
            actor = fixture.candidate
            outer = [actor, "--repo", root, "--lang=de", "capacity", "run", "--memory=640", "--", *public(actor, "de")]
            inherited = subprocess.run(outer, cwd=root, env=env, capture_output=True, timeout=30)
            assert inherited.returncode == 0 and marker in inherited.stderr and probe in inherited.stderr, (inherited.stdout, inherited.stderr[-7000:])
            assert b"512 MB reserv" not in inherited.stderr, inherited.stderr[-7000:]
            assert not list((gate/"queue").glob("*.json")) and not list((gate/"grants").glob("*.json"))
            results.append({"case":"inherited","exit":0,"output":inherited.stdout.decode()})

            for locale in (() if os.environ.get("SEMIO_GO_VERIFY_NATIVE_ONLY") == "1" else ("en", "de")):
                base_gate, base_env = configure(scratch/("base-"+locale),locale,False)
                physical_gate, physical_env = configure(scratch/("physical-"+locale),locale,True)
                baseline = run(fixture.predecessor, base_env, locale, 110)
                candidate = run(fixture.candidate, physical_env, locale)
                results.append(native_result(candidate,0,"installed-"+locale,True))
                assert baseline[0] == 0 and b"door.runtime" in baseline[2], baseline[:2]
                expected, actual = baseline[1].splitlines(), candidate[1].splitlines()
                assert expected[:-1] == actual[:-1] and b"Bun " in expected[-1], (expected,actual)
                fixture.check_clean(physical_gate,physical_env)
                results.append({"case":"retained-"+locale,"elapsedMs":baseline[3],"output":baseline[1].decode()})
        finally:
            state_alias.unlink()
    print(json.dumps(results, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
