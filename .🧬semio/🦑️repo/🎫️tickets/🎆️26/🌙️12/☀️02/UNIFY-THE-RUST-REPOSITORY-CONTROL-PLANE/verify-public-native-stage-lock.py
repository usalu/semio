"""Verify the public Stage lock and Cargo oracle with stage-only writes."""

import hashlib
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True
from stage_proof_cleanup import stage_proofs

ticket = Path(__file__).parent
root = next(parent for parent in ticket.parents if (parent / "Cargo.toml").is_file())
generated = ticket / "🗑️generated"
repo, cargo, short = [Path(argument).resolve(strict=True) for argument in sys.argv[1:]]
env = dict(os.environ, SEMIO_REPO_PROFILE="1", SEMIO_OFFLOAD="never", SEMIO_SOURCE_SNAPSHOT_MODE="off",
           SEMIO_LAND_CACHE=str(root / ".cache/l"))

def digest(bytes_):
    return hashlib.sha256(bytes_).hexdigest()

def run(argv, cwd, environment, timeout):
    with subprocess.Popen(argv, cwd=cwd, env=environment, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                          start_new_session=os.name == "posix",
                          creationflags=subprocess.CREATE_NEW_PROCESS_GROUP if os.name == "nt" else 0) as owned:
        live = environment.get("SEMIO_PROOF_STAGE_LIVE_DIAGNOSTICS")=="1" and argv[0]==repo
        if live:
            import threading
            import time
            started = time.monotonic()
            observed = []
            diagnostics = bytearray()
            def collect():
                for line in owned.stderr:
                    diagnostics.extend(line)
                    if b"[cargo-timing]" in line and len(observed)<8:
                        observed.append({"elapsedMs":round((time.monotonic()-started)*1000),"running":owned.poll() is None})
            reader=threading.Thread(target=collect)
            reader.start()
            output=[]
            stdout_reader=threading.Thread(target=lambda: output.append(owned.stdout.read()))
            stdout_reader.start()
            try:
                owned.wait(timeout=900)
            except (subprocess.TimeoutExpired, KeyboardInterrupt):
                owned.send_signal(signal.CTRL_BREAK_EVENT if os.name=="nt" else signal.SIGINT)
                try:
                    owned.wait(timeout=15)
                except subprocess.TimeoutExpired:
                    owned.terminate()
                    owned.wait(timeout=15)
                raise
            finally:
                reader.join()
                stdout_reader.join()
            print(json.dumps({"observed":observed,"totalMs":round((time.monotonic()-started)*1000)}),flush=True)
            if not any(row["running"] for row in observed):
                print(f"Stage exit={owned.returncode} stdout={output[0][-3000:]!r} stderr={bytes(diagnostics)[-16000:]!r}",file=sys.stderr,flush=True)
            assert any(row["running"] for row in observed), "Child diagnostics were not visible before Stage exited"
            return owned.returncode,output[0],bytes(diagnostics)
        try:
            stdout, stderr = owned.communicate(timeout=timeout)
        except (subprocess.TimeoutExpired, KeyboardInterrupt) as error:
            owned.send_signal(signal.CTRL_BREAK_EVENT if os.name == "nt" else signal.SIGINT)
            try:
                partial, diagnostics = owned.communicate(timeout=15)
            except subprocess.TimeoutExpired:
                owned.terminate()
                partial, diagnostics = owned.communicate(timeout=15)
            print(diagnostics[-16000:].decode(errors="replace"), file=sys.stderr, flush=True)
            if partial:
                print(partial[-3000:].decode(errors="replace"), file=sys.stderr, flush=True)
            error.add_note(f"Owned command exited {owned.returncode}") if hasattr(error, "add_note") else None
            raise
        return owned.returncode, stdout, stderr

with stage_proofs(root) as proofs, tempfile.TemporaryDirectory(prefix="sl-", dir=generated) as live_dir, \
     tempfile.TemporaryDirectory(prefix="sl-", dir=short) as physical:
    live = Path(live_dir)
    private = Path(physical)
    manifest_path = (live / "Cargo.toml").relative_to(root).as_posix()
    lock_path = (live / "Cargo.lock").relative_to(root).as_posix()
    original = b'[workspace]\n[package]\nname="stage_lock_public_probe"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n'
    (live / "Cargo.toml").write_bytes(original)
    (live / "lib.rs").write_text("pub fn evidence() -> u32 { 173 }\n")
    oracle = private / "oracle"
    shutil.copytree(live, oracle)
    cargo_env = dict(env, CARGO_HOME=str(private / "cargo"), RUSTC=str(cargo.with_name("rustc")),
                     RUSTC_WRAPPER="", RUSTC_WORKSPACE_WRAPPER="",
                     CARGO_BUILD_RUSTC_WRAPPER="", CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER="")
    checked = run([cargo, "generate-lockfile", "--offline"], oracle, cargo_env, 30)
    assert checked[0] == 0, checked
    old_lock = (oracle / "Cargo.lock").read_bytes()
    (live / "Cargo.lock").write_bytes(old_lock)
    new = original.replace(b"0.1.0", b"0.2.0")
    (oracle / "Cargo.toml").write_bytes(new)
    checked = run([cargo, "update", "--workspace", "--offline", "--manifest-path", "Cargo.toml"], oracle, cargo_env, 30)
    assert checked[0] == 0, checked
    expected = (oracle / "Cargo.lock").read_bytes()
    assert expected != old_lock
    selected_language = os.environ.get("SEMIO_PROOF_STAGE_LOCK_LANGUAGE")
    assert selected_language in (None, "en", "de")
    for language in (selected_language,) if selected_language else ("en", "de"):
        stage = private / language
        staged = stage / "tree" / manifest_path
        staged.parent.mkdir(parents=True)
        staged.write_bytes(new)
        record = {"version":1,"id":f"sl-{language}","lane":"proof","title":"Stage proof",
                  "bases":{manifest_path:digest(original)},"deletes":[]}
        (stage / "stage.json").write_text(json.dumps(record))
        (stage / "base").mkdir()
        (stage / "base" / digest(original)).write_bytes(original)
        proofs.append({"stage": str(stage.resolve())})
        status, stdout, stderr = run([repo, "--repo", root, f"--lang={language}", "stage", "lock", stage, "--json"],
                                     root, env, 360)
        print(stderr.decode(errors="replace"), file=sys.stderr, flush=True)
        assert status == 0, (status, stdout, stderr)
        by_phase = {}
        for line in stderr.splitlines():
            fields = line.split(b"\t")
            if len(fields) == 7 and fields[0].isdigit():
                by_phase.setdefault(fields[2], []).append(fields[6])
        assert by_phase.get(b"stage.lock.native") == [b"passed"], stderr
        assert by_phase.get(b"stage.lock.cargo") == [b"update"], stderr
        verdict = json.loads(stdout)
        assert verdict["status"] == "passed" and verdict["stage"] == str(stage), verdict
        assert (stage / "tree" / lock_path).read_bytes() == expected
        assert (stage / "base" / digest(old_lock)).read_bytes() == old_lock
        assert json.loads((stage / "stage.json").read_bytes())["bases"][lock_path] == digest(old_lock)
        assert (live / "Cargo.lock").read_bytes() == old_lock
        assert (live / "Cargo.toml").read_bytes() == original
        print(language, verdict, flush=True)
