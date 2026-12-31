"""🧪 Exercise native core identity across independent gzip writer and reader implementations."""
import hashlib
import io
from contextlib import redirect_stdout
import json
import runpy
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch

TICKET = Path(__file__).parent
VERIFIER = runpy.run_path(str(TICKET / "verify-component-output.py"))
WATCHER = runpy.run_path(str(TICKET / "watch-release-descriptors.py"))
LAW = json.loads((TICKET / "packed-core-fixture.json").read_text(encoding="utf-8"))
GENERATED = TICKET / "🗑️generated"
GENERATED.mkdir(exist_ok=True)

builder = (TICKET / "build-candidate.sh").read_text(encoding="utf-8").splitlines()
steps = [row for row in builder if row.startswith(("native_cores ", "step preflight ", "step smoke ", "SEMIO_RELEASE_KIND="))]
assert steps == [
    "native_cores sources",
    'step preflight repo tools exec --light bun -- "$T/verify-store-replay-closure.ts"',
    'SEMIO_RELEASE_KIND=release step pack repo ./📜️script.ts dev browser-pack stdio-gltf "$V" "$C"',
    'native_cores native-cores --candidate "$C"',
    'step smoke repo tools exec --light bun -- "$T/pages-smoke.ts" "$C"',
]


def compressed(raw):
    return subprocess.run(
        ["repo", "tools", "exec", "--light", "bun", "--", "--eval",
         "import { gzipSync } from 'node:zlib'; const bytes = Buffer.from(process.argv.at(-1), 'hex'); console.log(gzipSync(bytes).toString('hex'))", raw.hex()],
        check=True, capture_output=True, text=True,
    ).stdout.splitlines()


with TemporaryDirectory(dir=GENERATED) as directory:
    root = Path(directory).resolve()
    cut = root / "source with spaces"
    cut.mkdir()
    digest = hashlib.sha256(b"example source").hexdigest()
    snapshot = cut / ".snapshot.json"
    snapshot.write_text(json.dumps({"version": 1, "digest": digest}), encoding="utf-8")
    log = root / "describe.log"
    log.write_text(f"[snapshot] source root {cut} digest {digest}\n", encoding="utf-8")
    assert VERIFIER["resolve_descriptor_cut"](log) == cut
    earlier = root / "earlier transient cut"
    earlier.mkdir()
    (earlier / ".snapshot.json").write_text(json.dumps({"version": 1, "digest": "1" * 64}))
    log.write_text(
        f"[snapshot] source root {earlier} digest {'1' * 64}\n"
        '[script] {"owner":"workspace-root","command":"dev","stage":"loading"}\n'
        f"[snapshot] source root {cut} digest {digest}\n"
        '[script] {"owner":"workspace-root","command":"dev","stage":"complete"}\n',
        encoding="utf-8",
    )
    assert VERIFIER["resolve_descriptor_cut"](log) == cut

    workspace = root / "live workspace"
    workspace.mkdir()
    materialized = workspace / "model.rs"
    materialized.write_bytes(b"example source")
    rows = [("model.rs", digest), ("optional.rs", None)]
    VERIFIER["verify_source_rows"](workspace, rows, "stdio working source")
    for changed, body in ((materialized, b"latest source"), (workspace / "optional.rs", b"new source")):
        changed.write_bytes(body)
        try:
            VERIFIER["verify_source_rows"](workspace, rows, "stdio working source")
        except SystemExit as error:
            assert f"stdio working source differs: {changed.name}" in str(error)
        else:
            raise AssertionError("A stale working source was accepted")
        materialized.write_bytes(b"example source")

    snapshot.write_text(json.dumps({"version": 1, "digest": "0" * 64}), encoding="utf-8")
    try:
        VERIFIER["resolve_descriptor_cut"](log)
    except SystemExit as error:
        assert "digest differs" in str(error)
    else:
        raise AssertionError("Mismatched descriptor source was accepted")
    retry_log = root / "retry.log"
    report = "components describe: 2 component(s) described from release bytes; report release.json\n"
    loading = '[script] {"owner":"workspace-root","command":"dev","stage":"loading"}\n'
    complete = '[script] {"owner":"workspace-root","command":"dev","stage":"complete"}\n'
    retry_log.write_text(report + loading + complete, encoding="utf-8")
    assert not WATCHER["completed"](retry_log)
    retry_log.write_text(report + loading + report + complete, encoding="utf-8")
    assert WATCHER["completed"](retry_log)

    workspace = root / "stage"
    mock_ticket = workspace / ".🧬semio" / "ticket"
    fake_generated = mock_ticket / "🗑️generated"
    fake_generated.mkdir(parents=True)
    (fake_generated / "verified-release.sha256").write_text("a" * 64)
    checkout = root / "checkout"
    checkout.mkdir()
    main = WATCHER["main"]
    for producer_status in (7, 0):
        fresh_log = root / f"descriptor-{producer_status}.log"
        args = [str(mock_ticket / "watch-release-descriptors.py"), str(fresh_log), "--describe", "--seconds", "0"]
        stages = []

        def run_descriptor(command, **kwargs):
            if "--descriptors-only" in command:
                stages.append("preflight")
                return subprocess.CompletedProcess(command, 0)
            assert command[-4:] == ["dev", "browser-describe", "stdio-mesh", "stdio"]
            stages.append("describe")
            kwargs["stdout"].write(report + complete if producer_status == 0 else "Compile failed.\n")
            return subprocess.CompletedProcess(command, producer_status)

        def build_fresh_candidate(command, **kwargs):
            assert command[0] == "zsh"
            assert kwargs["env"]["SEMIO_GLTF_DESCRIPTOR_LOG"] == str(fresh_log)
            stages.append("build")
            return 0

        with patch.object(sys, "argv", args), patch.dict(main.__globals__, {"__file__": args[0]}), \
                patch.object(subprocess, "run", run_descriptor), patch.object(subprocess, "call", build_fresh_candidate), redirect_stdout(io.StringIO()):
            assert main() == producer_status
            try:
                main()
            except SystemExit as error:
                assert "already exists" in str(error)
            else:
                raise AssertionError("A previous descriptor log was reused")
        assert stages == (["preflight", "describe", "build"] if producer_status == 0 else ["preflight", "describe"])

    args = [str(mock_ticket / "watch-release-descriptors.py"), str(retry_log), "--checkout", str(checkout)]
    for stale, smoke_status in ((True, 0), (False, 0), (False, 7)):
        seen = []

        def run(command, **_):
            if any(str(arg).endswith("verify-component-output.py") for arg in command):
                seen.append("verify-current-source")
                if stale:
                    raise subprocess.CalledProcessError(1, command)
            elif "promote" in command:
                seen.append("dry-run" if "--dry-run" in command else "promote")
            else:
                raise AssertionError(command)

        def call(command, **_):
            if command[0] == "zsh":
                seen.append("build")
                return 0
            seen.append("checkout-smoke")
            return smoke_status

        with patch.object(sys, "argv", args), patch.dict(main.__globals__, {"__file__": args[0]}), \
                patch.object(subprocess, "run", run), patch.object(subprocess, "call", call), redirect_stdout(io.StringIO()):
            if stale:
                try:
                    main()
                except subprocess.CalledProcessError:
                    pass
                else:
                    raise AssertionError("A stale candidate passed the promotion guard")
            else:
                assert main() == smoke_status
        expected = ["build", "dry-run", "verify-current-source"]
        if not stale:
            expected.extend(["promote", "checkout-smoke"])
        assert seen == expected

    for case in LAW["cases"]:
        expected = {}
        files = []
        for core in LAW["cores"]:
            raw = bytes.fromhex(core["decodedHex"])
            digest = hashlib.sha256(raw).hexdigest()
            source = f"🔌️plugin-modules/{core['module']}/{core['file']}"
            expected[source] = {"bytes": len(raw), "sha256": digest}
            path = f"{source[:-5]}-{digest[:16]}.wasm.gz.bin"
            if case["name"] == "precompressed-by-vite":
                path = source + ".gz.bin"
            elif case["name"] == "two-names":
                files.append({"path": source + ".gz.bin", "content": expected[source]})
            if case["name"] == "missing-core" and files:
                continue
            content = expected[source].copy()
            if case["name"] == "wrong-content-digest":
                content["sha256"] = "0" * 64
            if case["name"] == "changed-decoded-bytes":
                raw = bytes([raw[0] ^ 1]) + raw[1:]
            output = root / path
            output.parent.mkdir(parents=True, exist_ok=True)
            encoded = next((line for line in compressed(raw) if line.startswith("1f8b")), "")
            assert encoded, "Managed Bun gzip writer produced no bytes"
            output.write_bytes(bytes.fromhex(encoded))
            files.append({"path": path, "content": content})
        if case["name"] == "extra-core":
            files.append({"path": "🔌️plugin-modules/🗄️stdio/extra/unlisted.wasm.gz.bin"})
        (root / "semio-release.json").write_text(json.dumps({"files": files}))
        try:
            VERIFIER["verify_packed_cores"](root, expected)
        except SystemExit as error:
            assert case.get("reason", "unexpected rejection") in str(error), (case["name"], error)
        else:
            assert "reason" not in case, case["name"]
        print(case["name"])
