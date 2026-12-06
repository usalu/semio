"""🐚 Compare ordinary Stage Cargo metadata to the pinned Cargo executable."""

import hashlib
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True
from stage_proof_cleanup import stage_proofs

ticket = Path(__file__).parent
root = next(parent for parent in ticket.parents if (parent / "Cargo.toml").is_file())
generated = ticket / "🗑️generated"
repo, cargo, short = [Path(argument).resolve(strict=True) for argument in sys.argv[1:]]
timeout = int(os.environ.get("SEMIO_PROOF_STAGE_CARGO_TIMEOUT", "420"))
selected_language = os.environ.get("SEMIO_PROOF_STAGE_CARGO_LANGUAGE")
assert selected_language in (None, "en", "de")
environment = dict(os.environ, SEMIO_REPO_PROFILE="1", SEMIO_OFFLOAD="never", SEMIO_SOURCE_SNAPSHOT_MODE="off",
                   SEMIO_LAND_CACHE=str(root / ".cache/l"))
manifest = b'[workspace]\n[package]\nname="stage_metadata_probe"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n'
staged_manifest = manifest.replace(b"0.1.0", b"0.2.0")
manifest_digest = hashlib.sha256(manifest).hexdigest()


def run(argv, cwd, environment, timeout):
    with subprocess.Popen(argv, cwd=cwd, env=environment, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                          start_new_session=os.name == "posix",
                          creationflags=subprocess.CREATE_NEW_PROCESS_GROUP if os.name == "nt" else 0) as child:
        try:
            stdout, stderr = child.communicate(timeout=timeout)
        except (subprocess.TimeoutExpired, KeyboardInterrupt):
            child.send_signal(signal.CTRL_BREAK_EVENT if os.name == "nt" else signal.SIGINT)
            try:
                stdout, stderr = child.communicate(timeout=20)
            except subprocess.TimeoutExpired:
                child.terminate()
                stdout, stderr = child.communicate(timeout=15)
            print(stderr.decode(errors="replace")[-20000:], file=sys.stderr, flush=True)
            raise
    assert child.returncode == 0, (child.returncode, stdout[-3000:], stderr[-20000:])
    return stdout, stderr


def profiles(stderr):
    phases = {}
    for line in stderr.splitlines():
        fields = line.split(b"\t")
        if len(fields) == 7 and fields[0].isdigit():
            phases.setdefault(fields[2], []).append(fields[6])
    return phases


def metadata_lines(lines):
    observed = []
    for line in lines:
        if line.startswith("{"):
            row = json.loads(line)
            if "packages" in row:
                observed.append(row)
    assert len(observed) <= 1, observed
    return observed[0] if observed else None


with stage_proofs(root) as proofs, tempfile.TemporaryDirectory(prefix="sc-", dir=generated) as live_dir, \
     tempfile.TemporaryDirectory(prefix="sc-", dir=short) as physical:
    live = Path(live_dir)
    private = Path(physical)
    (live / "Cargo.toml").write_bytes(manifest)
    (live / "lib.rs").write_text("pub fn evidence() -> u32 { 173 }\n")
    relative = (live / "Cargo.toml").relative_to(root).as_posix()
    cargo_env = dict(environment, CARGO_HOME=str(private / "cargo"), RUSTC=str(cargo.with_name("rustc")),
                     RUSTC_WRAPPER="", RUSTC_WORKSPACE_WRAPPER="",
                     CARGO_BUILD_RUSTC_WRAPPER="", CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER="")

    direct = ["--tool", "semio"] if os.environ.get("SEMIO_PROOF_STAGE_CARGO_TOOL") == "semio" else []
    isolated = os.environ.get("SEMIO_PROOF_STAGE_CARGO_ISOLATED") == "1"
    admission = ["--store=isolated"] if isolated else []
    for language, wrapper, format_words in (("en", direct, ["--format-version", "1"]),
                                             ("de", ["build", "--tool", "semio"], ["--format-version=1"])):
        if selected_language is not None and language != selected_language:
            continue
        stage = private / language
        tree = stage / "tree" / relative
        tree.parent.mkdir(parents=True)
        tree.write_bytes(staged_manifest)
        record = stage / "stage.json"
        record.write_text(json.dumps({"version":1,"id":f"sc-{language}","lane":"proof","title":"Stage Cargo proof",
                                      "bases":{relative:manifest_digest},"deletes":[]}))
        base = stage / "base" / manifest_digest
        base.parent.mkdir()
        base.write_bytes(manifest)
        held = {path: path.read_bytes() for path in (tree, record, base)}
        argv = ["metadata", "--no-deps", *format_words, "--offline", *(["--locked"] if isolated else []), "--manifest-path", relative]
        started = time.monotonic()
        proofs.append({"stage": str(stage.resolve())})
        stdout, stderr = run([repo, "--repo", root, f"--lang={language}", *wrapper, "stage", "cargo", stage, "--json", *admission,
                              "--", *argv], root, environment, timeout)
        verdict = json.loads(stdout)
        assert verdict["status"] == "passed" and verdict["command"] == "cargo" and verdict["stage"] == str(stage), verdict
        overlay = Path(verdict["overlay"])
        assert overlay.is_relative_to(Path(environment["SEMIO_LAND_CACHE"])), overlay
        assert (overlay / relative).read_bytes() == staged_manifest
        streamed = metadata_lines(stderr.decode(errors="strict").splitlines())
        observed = metadata_lines(verdict["lines"]) or streamed
        assert observed == streamed and observed is not None, verdict
        assert observed["packages"][0]["version"] == "0.2.0", observed
        assert Path(observed["packages"][0]["manifest_path"]) == overlay / relative, observed
        oracle, _ = run([cargo, *argv], overlay, cargo_env, 30)
        expected = json.loads(oracle)
        directory_keys = ("target_directory", "build_directory")
        for key in directory_keys:
            assert observed.get(key) is None or Path(observed[key]).is_absolute(), observed
        comparable = lambda value: {key: member for key, member in value.items() if key not in directory_keys}
        assert comparable(observed) == comparable(expected), (observed, expected)
        by_phase = profiles(stderr)
        assert by_phase.get(b"stage.cargo.native") == [b"passed"], stderr
        assert by_phase.get(b"stage.cargo.child") == [b"metadata"], stderr
        assert b"\tdoor.runtime\t" in stderr, "expected registered Cargo helper startup"
        if isolated:
            assert by_phase.get(b"cargo.metadata.disk") == [b"isolated"], stderr
            assert by_phase.get(b"cargo.metadata.inspection") == [b""], stderr
            assert Path(observed["target_directory"]).is_absolute() and not Path(observed["target_directory"]).exists()
            if "build_directory" in observed:
                assert not Path(observed["build_directory"]).exists()
        assert {path: path.read_bytes() for path in held} == held
        assert (live / "Cargo.toml").read_bytes() == manifest
        assert not list((stage / "tree").rglob("Cargo.lock"))
        assert not (live / "Cargo.lock").exists()
        print(json.dumps({"language":language,"wrapped":"build" in wrapper,"explicitTool":"--tool" in wrapper,"native":True,"version":"0.2.0",
                          "elapsedMs":round((time.monotonic()-started)*1000,1),
                          "cargoMetadataSha256":hashlib.sha256(oracle).hexdigest()}), flush=True)
