'''🧪 Verifies the Print custody channel and ordinary native Tectonic reports.'''
from hashlib import sha256
import json
import os
from pathlib import Path
import runpy
import select
import shlex
import sqlite3
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True
ticket = Path(__file__).resolve().parent
runtime = runpy.run_path(str(ticket / "verify-native-runtime-versions.py"))
proof, fixture, generated, root, marker = (runtime[key] for key in ("proof","fixture","generated","root","marker"))
row = next(item for item in proof["table"]["tools"] if item["id"] == "tectonic")
version = json.loads((root / row["pin"]["file"]).read_bytes())["version"]
schema = (root / row["setup"]["script"]).with_name("🧬️schema") / "🔣️.json"
policy = json.loads(schema.read_bytes())["$defs"]["VerificationCustody"]["const"]
prefix = policy["prefix"].encode()


def line_from(child, deadline):
    while time.monotonic() < deadline:
        if not select.select([child.stdout], [], [], max(0, deadline - time.monotonic()))[0]:
            break
        line = child.stdout.readline(policy["maximumLineBytes"] + 1)
        if not line:
            break
        if line.startswith(prefix):
            return json.loads(line[len(prefix):])
    raise AssertionError("Print custody frame not received")


def locked(database, expected):
    connection = sqlite3.connect(database.as_uri() + "?mode=rw", uri=True, timeout=0)
    try:
        try:
            connection.execute("BEGIN IMMEDIATE")
        except sqlite3.OperationalError as error:
            assert expected and "lock" in str(error).lower(), error
        else:
            assert not expected, "The Print scratch lock was available before release"
            connection.rollback()
    finally:
        connection.close()


def issuer_check(cancel=False, inherited=False):
    with tempfile.TemporaryDirectory(prefix="pi-", dir=generated) as scratch:
        scratch = Path(scratch)
        if inherited:
            env = dict(os.environ)
            gate = Path(env["SEMIO_HOST_CAPACITY_DIRECTORY"])
        else:
            gate, env = fixture.prepare(scratch / "actor", "en", False)
        token = "91" * 16
        env[policy["environment"]] = token
        command = [fixture.predecessor, "--repo", root, "--lang=en", "tools", "verify", "tectonic"]
        with (scratch / "stderr.log").open("w+b") as output:
            child = subprocess.Popen(command, cwd=root, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                     stderr=output, bufsize=0)
            try:
                ready = line_from(child, time.monotonic() + 100)
                assert {k: ready[k] for k in ("kind","token","version")} == {"kind":policy["ready"],"token":token,"version":1}
                directory = Path(ready["directory"])
                resource = "artifact-scratch-private:" + sha256(str(directory).encode()).hexdigest()
                database = root / ".cache/b/l/m/data" / (sha256(resource.encode()).hexdigest() + ".sqlite")
                assert directory.is_dir() and Path(ready["program"]).name == "tectonic"
                locked(database, True)
                if inherited:
                    grants = list((gate / "grants").glob("*.json"))
                    assert [row.stem for row in grants] == [env["SEMIO_HOST_CAPACITY_GRANT"]], grants
                    exported = Path(env["SEMIO_PRINT_PROOF_GRANT_OUT"])
                    keys = ("SEMIO_HOST_CAPACITY_GRANT","SEMIO_HOST_CAPACITY_PLAN","SEMIO_HOST_CAPACITY_DIRECTORY")
                    exported.write_text(json.dumps({key: env[key] for key in keys}))
                    deadline = time.monotonic() + 40
                    while not exported.with_suffix(".done").exists() and time.monotonic() < deadline:
                        time.sleep(.025)
                    assert exported.with_suffix(".done").exists(), "Scope sibling check did not settle"
                    probe_env = {**env, **ready["temporary"]}
                    probe_env.pop("SEMIO_SCRIPT_PROCESS_INVOCATION",None)
                    result = subprocess.run([ready["program"],policy["probeArgument"]],cwd=directory,env=probe_env,
                                            capture_output=True,timeout=20)
                    assert result.returncode == 0 and (result.stdout + result.stderr).decode().strip() == policy["versionPrefix"] + version, result
                    locked(database, True)
                if cancel:
                    child.stdin.close()
                    assert child.wait(timeout=30) != 0
                else:
                    reply = {"token":token,"version":1,"kind":policy["release"]}
                    child.stdin.write(prefix + json.dumps(reply).encode() + b"\n")
                    child.stdin.close()
                    settled = line_from(child, time.monotonic() + 30)
                    assert settled == {"kind":policy["settled"],"token":token,"version":1}
                    assert child.wait(timeout=10) == 0
                assert not directory.exists()
                if database.exists():
                    locked(database, False)
                if inherited:
                    print("8.0.421 [/proof]")
                else:
                    fixture.check_clean(gate, env)
                    print("Print issuer retained the SQLite scratch lease and retired the directory after " +
                          ("the native client disconnected" if cancel else "the mandatory recheck"))
            except:
                output.seek(0)
                print(output.read().decode(errors="replace")[-12000:], file=sys.stderr)
                raise
            finally:
                if child.poll() is None:
                    child.terminate()
                    child.wait(timeout=15)


def inherited_issuer_check():
    with tempfile.TemporaryDirectory(prefix="ph-", dir=generated) as scratch:
        scratch = Path(scratch)
        gate, env = fixture.prepare(scratch / "actor", "en", True)
        sdk = scratch / "sdk"
        sdk.mkdir()
        launcher = sdk / "dotnet"
        command = [sys.executable, __file__, fixture.candidate, fixture.predecessor, fixture.initializer, "--issuer-inherited"]
        launcher.write_text('#!/bin/sh\n[ "$#" = 1 ] && [ "$1" = --list-sdks ] || exit 78\nexec '+
                            " ".join(shlex.quote(str(item)) for item in command)+"\n")
        launcher.chmod(0o755)
        env["DOTNET_ROOT"] = str(sdk)
        exported = scratch / "context.json"
        env["SEMIO_PRINT_PROOF_GRANT_OUT"] = str(exported)
        parent = subprocess.Popen(proof["command"]("en", "dotnet"), cwd=root, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        try:
            until = time.monotonic() + 100
            while (not exported.exists() or not exported.stat().st_size) and parent.poll() is None and time.monotonic() < until:
                time.sleep(.025)
            if not exported.exists():
                stdout, stderr = parent.communicate(timeout=10)
                raise AssertionError((parent.returncode, stdout, stderr[-15000:]))
            foreign = {**env, **json.loads(exported.read_text()), policy["environment"]:"62"*16}
            sibling = subprocess.run([fixture.predecessor, "--repo", root, "--lang=en", "tools", "verify", "tectonic"],
                cwd=root, env=foreign, input=b"", capture_output=True, timeout=30)
            assert sibling.returncode and b"Native capacity ledger requires its physical writer" in sibling.stderr
            assert prefix not in sibling.stdout
            exported.with_suffix(".done").touch()
            stdout, stderr = parent.communicate(timeout=30)
            assert parent.returncode == 0 and str(launcher).encode() in stdout, (stdout, stderr[-15000:])
            fixture.check_clean(gate, env)
            print("Print issuer retained the matching native grant and refused a sibling outside the holder ancestry")
        finally:
            if parent.poll() is None:
                exported.with_suffix(".done").touch()
                parent.terminate()
                parent.communicate(timeout=15)


def public_checks(physical_gate=None):
    with tempfile.TemporaryDirectory(prefix="pv-", dir=generated) as scratch:
        for locale in ("en", "de"):
            if physical_gate:
                gate = physical_gate.resolve(strict=True)
                assert (gate / "ledger.version").is_file(), "Physical native ledger required"
                env = {**os.environ, "SEMIO_HOST_CAPACITY_DIRECTORY": str(gate), "SEMIO_REPO_PROFILE": "1"}
            else:
                gate, env = fixture.prepare(Path(scratch) / locale, locale, True)
            env["SEMIO_TOOL_TECTONIC"] = "/missing-override"
            result = proof["run"](locale, env, "tectonic")
            assert result.returncode == 0 and marker in result.stderr, (result.returncode, result.stdout, result.stderr[-12000:])
            assert result.stderr.count(b"tools.verify.native-print.probe") == 1
            phases = [line for line in result.stderr.splitlines() if line.startswith(b"[tool-hook-phase] tectonic")]
            assert len(phases) == 7 and phases[-2].endswith(b"recheck") and phases[-1].endswith(b"complete"), phases
            assert row["setup"]["script"].encode() in result.stdout
            assert result.stdout.splitlines()[1].split()[1:3] == [version.encode(), version.encode()]
            if physical_gate:
                assert not list((gate / "queue").glob("*.json")) and not list((gate / "grants").glob("*.json"))
            else:
                fixture.check_clean(gate, env)
            print(f"{locale} native Print custody and Tectonic {version} verified")


if __name__ == "__main__":
    if "--issuer-inherited" in sys.argv[4:]:
        issuer_check(inherited=True)
    elif "--inherited-scope" in sys.argv[4:]:
        inherited_issuer_check()
    elif any(flag in sys.argv[4:] for flag in ("--issuer-only", "--issuer-cancel")):
        issuer_check("--issuer-cancel" in sys.argv[4:])
    else:
        capacity = next((Path(option.split("=", 1)[1]) for option in sys.argv[4:]
                         if option.startswith("--capacity-directory=")), None)
        public_checks(capacity)
