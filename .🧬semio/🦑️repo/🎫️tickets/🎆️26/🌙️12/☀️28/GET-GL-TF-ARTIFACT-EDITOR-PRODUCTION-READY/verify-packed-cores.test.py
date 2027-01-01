"""🧪 Exercise native core identity across independent gzip writer and reader implementations."""
import hashlib
import io
from contextlib import redirect_stdout
import json
import os
import re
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
    'step smoke repo capacity run --operation=test-file -- repo tools exec --light bun -- "$T/pages-smoke.ts" "$C"',
]

browser = (TICKET / "pages-smoke.ts").read_text(encoding="utf-8")
full_start = browser.index("async function smoke(")
full_end = browser.index('} else if (process.argv[2] === "--check-viewport-picking")', full_start)
full_smoke = browser[full_start:full_end]
assert full_smoke.count("launchSmokeBrowser()") == 1
assert "if (shellOnly) return await finish(" in full_smoke
assert "shellOnly ? undefined : await verifyViewportPicking(browser, restored.origin)" in full_smoke
assert browser.rindex("await smoke(folder, shellOnly, filesByPath)") < browser.rindex("await writeFile(verified,")



def compressed(raw):
    return subprocess.run(
        ["repo", "tools", "exec", "--light", "bun", "--", "--eval",
         "import { gzipSync } from 'node:zlib'; const bytes = Buffer.from(process.argv.at(-1), 'hex'); console.log(gzipSync(bytes).toString('hex'))", raw.hex()],
        check=True, capture_output=True, text=True,
    ).stdout.splitlines()


def verify_hub_member_preflight(root):
    """🧩 Compare the early release gate with Cargo for missing and arrived manifests."""
    hub = root / "🌎️hub"
    hub.mkdir()
    manifest = hub / "Cargo.toml"
    manifest.write_text('[workspace]\nresolver = "3"\nmembers = ["mount"]\n', encoding="utf-8")
    machine = root / ".cache" / "f" / "machine.json"
    machine.parent.mkdir(parents=True)
    machine.write_text(json.dumps({
        "version": 1, "originId": "g1-m21", "groupId": "g1",
        "storeRoot": str(root / "unreachable-fleet-store"),
    }), encoding="utf-8")
    helper = (TICKET / "verify-store-replay-closure.ts").resolve()
    entry = (
        "import { pathToFileURL } from 'node:url';"
        f"process.chdir({json.dumps(str(root))});"
        "process.argv.push('--descriptors-only');"
        f"await import(pathToFileURL({json.dumps(str(helper))}).href);"
    )
    env = {**os.environ, "SEMIO_LANGUAGE": "en"}
    for present in (False, True):
        if present:
            member = hub / "mount"
            (member / "src").mkdir(parents=True)
            (member / "Cargo.toml").write_text(
                '[package]\nname = "mount-fixture"\nversion = "0.1.0"\nedition = "2024"\n',
                encoding="utf-8",
            )
            (member / "src" / "lib.rs").write_text("", encoding="utf-8")
        preflight = subprocess.run(
            ["repo", "tools", "exec", "--light", "bun", "--", "-e", entry],
            env=env, capture_output=True, encoding="utf-8", timeout=35,
        )
        start = re.search(r"^\[\s*\{", preflight.stdout, re.MULTILINE)
        assert start is not None, preflight.stderr
        rows, _ = json.JSONDecoder().raw_decode(preflight.stdout[start.start():])
        gate = next(row for row in rows if row["target"] == "cargo-workspace-members")
        cargo = subprocess.run(
            ["repo", "tools", "exec", "--light", "cargo", "--", "metadata", "--offline",
             "--no-deps", "--format-version", "1", "--manifest-path", str(manifest)],
            env=env, capture_output=True, encoding="utf-8", timeout=35,
        )
        assert gate["ready"] is present and (cargo.returncode == 0) is present, gate


with TemporaryDirectory(dir=GENERATED) as directory:
    root = Path(directory).resolve()
    fixture_workspace = root / "w"
    fixture_workspace.mkdir()
    verify_hub_member_preflight(fixture_workspace)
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

    materialized.write_bytes(b"changed required source")
    (workspace / "optional.rs").write_bytes(b"new optional source")
    try:
        VERIFIER["verify_source_rows"](workspace, rows, "stdio working source")
    except SystemExit as error:
        assert "differs: model.rs" in str(error)
        assert "optional.rs" in str(error), "Report every source difference available for reconciliation"
    else:
        raise AssertionError("A source inventory with multiple differences was accepted")
    materialized.write_bytes(b"example source")
    (workspace / "optional.rs").unlink()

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

    native_log = root / "native.log"
    native_digest = hashlib.sha256(b"native receipt").hexdigest()
    candidate = root / "published" / native_digest / "candidate"
    candidate.mkdir(parents=True)
    native_cores = [{
        "pluginId": plugin, "directory": core["module"], "file": core["file"],
        "bytes": len(bytes.fromhex(core["decodedHex"])), "sha256": hashlib.sha256(bytes.fromhex(core["decodedHex"])).hexdigest(),
    } for plugin, core in zip(("stdio", "stdio-mesh"), LAW["cores"], strict=True)]
    native = {"version": 1, "variant": "stdio-gltf", "owner": "os-dev:local-site-candidate:stdio-gltf:react",
              "path": str(candidate), "receiptSha256": native_digest, "nativeCores": native_cores}
    site = f"Local site stdio-gltf: {candidate}\n"
    native_log.write_text(json.dumps(native) + "\n" + site + complete, encoding="utf-8")
    actual_candidate, actual_digest, actual_cores = WATCHER["native_candidate"](native_log)
    with native_log.open("a", encoding="utf-8") as output:
        output.write("Run managed-instance ended with exit code 0: output and log in managed storage\n")
    assert WATCHER["native_candidate"](native_log) == (actual_candidate, actual_digest, actual_cores)
    assert (actual_candidate, actual_digest) == (candidate, native_digest)
    assert actual_cores == {f"🔌️plugin-modules/{core['directory']}/{core['file']}": {"bytes": core["bytes"], "sha256": core["sha256"]}
                            for core in native_cores}
    for evidence, terminal in [
        (native, ""), ({**native, "receiptSha256": "0" * 64}, complete),
        (native, complete + "Run managed-instance ended with exit code 1: output and log in managed storage\n"),
        ({**native, "nativeCores": native_cores[:1]}, complete),
        ({**native, "nativeCores": native_cores + native_cores[:1]}, complete),
        ({**native, "nativeCores": [{**native_cores[0], "directory": "../foreign"}, native_cores[1]]}, complete),
    ]:
        native_log.write_text(json.dumps(evidence) + "\n" + site + terminal, encoding="utf-8")
        try:
            WATCHER["native_candidate"](native_log)
        except SystemExit:
            pass
        else:
            raise AssertionError("Invalid native release evidence was accepted")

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
    receipt = checkout / ".semio-site.json"
    cases = (
        (True, 0, None, False),
        (False, 0, None, False),
        (False, 7, b"old receipt", False),
        (False, 0, b"old receipt", True),
        (False, 0, None, True),
    )
    for stale, smoke_status, baseline, destination_changed in cases:
        receipt.unlink(missing_ok=True)
        if baseline is not None:
            receipt.write_bytes(baseline)
        expected_key = hashlib.sha256(baseline).hexdigest() if baseline is not None else "absent"
        seen = []

        def run(command, **_):
            if any(str(arg).endswith("verify-component-output.py") for arg in command):
                seen.append("verify-current-source")
                if stale:
                    raise subprocess.CalledProcessError(1, command)
                if destination_changed:
                    receipt.write_bytes(b"concurrent publication")
            elif "promote" in command:
                assert command[command.index("--expected-destination-receipt") + 1] == expected_key
                dry = "--dry-run" in command
                seen.append("dry-run" if dry else "promote")
                if not dry and destination_changed:
                    assert receipt.read_bytes() == b"concurrent publication"
                    raise subprocess.CalledProcessError(1, command)
            else:
                raise AssertionError(command)

        def call(command, **_):
            if command[0] == "zsh":
                seen.append("build")
                return 0
            assert command == ["repo", "capacity", "run", "--operation=test-file", "--",
                               "repo", "tools", "exec", "--light", "bun", "--",
                               mock_ticket / "pages-smoke.ts", checkout]
            seen.append("checkout-smoke")
            return smoke_status

        with patch.object(sys, "argv", args), patch.dict(main.__globals__, {"__file__": args[0]}), \
                patch.object(subprocess, "run", run), patch.object(subprocess, "call", call), redirect_stdout(io.StringIO()):
            if stale or destination_changed:
                try:
                    main()
                except subprocess.CalledProcessError:
                    pass
                else:
                    raise AssertionError("A stale candidate or changed destination passed the promotion guard")
            else:
                assert main() == smoke_status
        expected = ["build", "dry-run", "verify-current-source"]
        if not stale:
            expected.append("promote")
            if not destination_changed:
                expected.append("checkout-smoke")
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
