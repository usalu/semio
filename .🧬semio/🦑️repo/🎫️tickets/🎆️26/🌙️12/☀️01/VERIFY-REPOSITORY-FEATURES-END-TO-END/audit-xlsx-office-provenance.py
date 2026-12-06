"""🧾 Exercise Office publication evidence using deterministic fixture digests."""

from contextlib import redirect_stdout
from hashlib import sha256
from io import StringIO
import os
import importlib.util
import json
from pathlib import Path
import runpy
import signal
from subprocess import CompletedProcess, Popen
import sys
import tempfile
from unittest.mock import patch


TICKET = Path(__file__).resolve().parent
SOURCES = ("🌎️hub/🧩️compositions/🗄️stdio", "🧩️extensions/💼️office", "🗃️apps")
FAMILIES = ("📝️docx", "📽️pptx", "📊️xlsx", "📰️idml")


def verify_replay_admission(replay, digest, *, admitted):
    """🚦 Exercise the direct replay entry point before any browser work."""
    replay.BROWSER_PIN = None
    with patch.object(sys, "argv", ["xlsx-replay.py", "--core-sha256", digest, "--profile", "strict"]), patch.object(replay, "execute") as execute:
        if admitted:
            replay.main()
            execute.assert_called_once()
            return
        try:
            replay.main()
        except SystemExit as error:
            assert "does not cover the current XLSX source" in str(error), error
        else:
            raise AssertionError("digest-pinned replay accepted incomplete source evidence")
        execute.assert_not_called()


def verify_build_wrapper(ticket, evidence):
    """🪟 Stop a successfully built component when its publication check refuses."""
    script = TICKET / "run-xlsx-office-and-browser.py"
    successful = CompletedProcess([], 0)
    failed = CompletedProcess([], 1)
    witness = CompletedProcess([], 0, json.dumps(evidence), "")
    rejected = CompletedProcess([], 1, json.dumps(evidence), "")
    cases = (
        ([failed], "schema setup failed"),
        ([successful, failed], "input schema validation failed"),
        ([successful, successful, failed], "Office iteration failed"),
        ([successful, successful, successful, rejected], "publication check failed"),
        ([successful, successful, successful, witness, failed], 1),
        ([successful, successful, successful, witness, successful, rejected], "Office final publication check failed"),
        ([successful, successful, successful, witness, successful, CompletedProcess([], 0, json.dumps({**evidence, "source_tree_sha256": "1" * 64}), "")], "changed during browser replay"),
        ([successful, successful, successful, witness, successful, witness], 0),
    )
    for results, reason in cases:
        with patch.object(sys, "argv", [str(script), str(ticket), "fixture-build.log"]), patch("subprocess.run", side_effect=results) as run:
            try:
                runpy.run_path(str(script), run_name="__main__")
            except SystemExit as error:
                if isinstance(reason, str):
                    assert reason in str(error), error
                else:
                    assert error.code == reason, error
            else:
                raise AssertionError("build wrapper did not return a verdict")
            assert run.call_count == len(results)
            assert run.call_args_list[0].args[0][-1].endswith("restore-xlsx-schema-inputs.py")
            if len(results) >= 2:
                assert "--inputs-only" in run.call_args_list[1].args[0]
            if reason == 0:
                command = run.call_args_list[-2].args[0]
                assert run.call_args_list[-1].args[0][-1] == "--publication-check"
                assert command[command.index("--sealed-source-tree") + 1] == evidence["source_tree_sha256"]
                options = run.call_args_list[1].args[0]
                assert options[options.index("--inputs-only") + 1:] == command[command.index("--all-cases"):] == ["--all-cases"]


def verify_sealed_wrapper(directory, evidence):
    """🔒 Verify that replay uses the same captured publication on both sides of browser execution."""
    script = TICKET / "run-xlsx-sealed-replay.py"
    witness = directory / "sealed-publication.json"
    witness.write_text(json.dumps(evidence), encoding="utf-8")
    checkout = directory / "sealed"
    for mode in ("--inputs-only", "--dry-run", "--publication-check", "--captured-publication=other.json", "--sealed-source-tree=other", "--core-sha256=other"):
        argv = [str(script), str(witness), mode]
        with patch.object(sys, "argv", argv), patch("subprocess.check_output") as checks, patch("subprocess.Popen") as browser:
            try:
                runpy.run_path(str(script), run_name="__main__")
            except SystemExit as error:
                assert error.code == 2, (mode, error)
            else:
                raise AssertionError(f"sealed replay accepted control option {mode}")
            checks.assert_not_called()
            browser.assert_not_called()
    for fresh, after in ((True, evidence), (False, {**evidence, "core_sha256": "9" * 64})):
        run = directory / f"sealed-wrapper-{fresh}"
        run.mkdir()
        argv = [str(script), str(witness), "--sealed-source-root", str(checkout), "--profile", "strict"]
        reports = [json.dumps(evidence), json.dumps(after)]
        with patch.object(sys, "argv", argv), patch("tempfile.mkdtemp", return_value=run), patch("subprocess.check_output", side_effect=reports) as checks, patch("subprocess.Popen") as browser:
            child = browser.return_value.__enter__.return_value
            child.stdout = ["fixture browser pass\n"]
            child.wait.return_value = 0
            try:
                runpy.run_path(str(script), run_name="__main__")
            except SystemExit as error:
                assert not fresh and "differs from the requested sealed witness" in str(error), error
            else:
                assert fresh, "changed Office publication was accepted after browser replay"
        assert checks.call_count == 2
        for call in checks.call_args_list:
            command = call.args[0]
            assert command[-5:] == ["--publication-check", "--sealed-source-tree", evidence["source_tree_sha256"], "--sealed-source-root", str(checkout)]
        browser.assert_called_once()
        assert browser.call_args.args[0][-3:] == ["--all-cases", "--profile", "strict"]
        assert browser.call_args.args[0][-5:-3] == ["--sealed-source-root", str(checkout)]
        assert (run / "stdout.log").read_text(encoding="utf-8") == "fixture browser pass\n"


def verify_batched_inputs(replay, directory):
    """🧪 Every distinct retained input is admitted once under the same schema process."""
    first = directory / "shared.xlsx"
    second = directory / "other.xlsx"
    first.write_bytes(b"fixture")
    second.write_bytes(b"fixture")
    cases = [("one", first), ("another", second), ("shared", first)]
    with patch.object(replay, "run") as run:
        audit = replay.validate_inputs("strict", cases, directory)
        assert audit.name == "audit-xlsx-ecma-schema.py"
        run.assert_called_once_with(replay.schema(audit, "--profile", "strict", first, second), directory / "strict-input-schema.log")
    with patch.object(replay, "run") as run:
        try:
            replay.validate_inputs("strict", [*cases, ("missing", directory / "missing.xlsx")], directory)
        except FileNotFoundError:
            pass
        else:
            raise AssertionError("missing input was accepted")
        run.assert_not_called()


def verify_storage_link(replay, directory):
    """🗂️ Check owned data remains intact when either platform removes its alias."""
    data = directory / "private-data"
    alias = directory / "x"
    data.mkdir()
    witness = data / "retained"
    witness.write_bytes(b"fixture")
    with replay.replay_storage_link(data, alias) as linked:
        assert linked == alias and (alias / witness.name).read_bytes() == b"fixture"
    assert not alias.exists() and witness.is_file()
    previous = signal.getsignal(signal.SIGTERM)
    try:
        with replay.replay_interrupts(), replay.replay_storage_link(data, alias):
            signal.raise_signal(signal.SIGTERM)
    except replay.ReplayInterrupted as error:
        assert error.number == signal.SIGTERM
    else:
        raise AssertionError("SIGTERM did not unwind replay ownership")
    assert signal.getsignal(signal.SIGTERM) == previous
    assert not alias.exists() and witness.read_bytes() == b"fixture"
    with patch.object(replay, "os", type("Windows", (), {"name": "nt"})()), patch.object(replay.subprocess, "run") as run, patch.object(replay.Path, "rmdir") as remove:
        with replay.replay_storage_link(data, alias):
            run.assert_called_once()
            assert run.call_args.args[0][-2:] == [str(data), str(alias)]
            assert run.call_args.kwargs["check"] is True
        remove.assert_called_once()


def verify_signal_stops_process(replay, directory):
    """🛑 Unwind a real process group and remove its owned alias after SIGTERM."""
    if os.name == "nt":
        return
    data = directory / "child-data"
    alias = directory / "child-link"
    data.mkdir()
    witness = data / "retained"
    witness.write_bytes(b"fixture")
    with Popen([sys.executable, "-c", "import time; time.sleep(60)"], **replay.owned_process_group()) as child:
        try:
            with replay.replay_interrupts(), replay.replay_storage_link(data, alias):
                try:
                    assert child.poll() is None
                    signal.raise_signal(signal.SIGTERM)
                finally:
                    replay.terminate(child)
        except replay.ReplayInterrupted as error:
            assert error.number == signal.SIGTERM
        else:
            raise AssertionError("SIGTERM did not unwind the process owner")
        assert child.poll() is not None
    assert not alias.exists() and witness.read_bytes() == b"fixture"


def main():
    """🔬 Check complete coverage, an omitted family source, and a mismatched receipt facet."""
    spec = importlib.util.spec_from_file_location("xlsx_replay", TICKET / "xlsx-replay.py")
    replay = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(replay)
    composition, extension, apps = SOURCES
    partition_sources = {
        f"{composition}/{extension}/🦀️.rs",
        f"{composition}/{extension}/🧩️component/🦀️.rs",
        *(f"{composition}/{apps}/{family}/{suffix}" for family in FAMILIES for suffix in ("🦀️.rs", "🪪️registration/🦀️.rs")),
    }
    zip_codec = '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/🏅️standards/🔖️2.0/🪆️subsets/🧱️base/🚪️io/🔍️inspect-decode-and-sniff/🦀️.rs'
    zip_owner = '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/📦️opc/📦️packages/🦀️rust/🦀️.rs'
    source_schema = f"{replay.XLSX_BASE}/🧬️schema/🧬️mutations/📇set-content-type/🧬️schema/🔣️.json"
    zip_manifest = f"{replay.ZIP_ROOT}/📦️opc/📦️packages/🦀️rust/Cargo.toml"
    office_manifest = f"{replay.OFFICE}/🧩️component/📦️packages/🦀️rust/Cargo.toml"
    assert office_manifest in replay.REQUIRED_MANIFESTS
    assert all((replay.ROOT / path).is_file() for path in replay.REQUIRED_MANIFESTS)
    replay.REQUIRED_MANIFESTS = {office_manifest, "schema-model/Cargo.toml"}
    assert all((replay.ROOT / path).is_file() for path in replay.REQUIRED_RETAINED_SOURCES)
    route_source = "store-preparation/shared-route.rs"
    replay.REQUIRED_RETAINED_SOURCES = {route_source, "store-preparation/lib.rs"}
    source_paths = replay.REQUIRED_SOURCES | replay.REQUIRED_MANIFESTS | replay.REQUIRED_RETAINED_SOURCES | partition_sources | {zip_codec, zip_owner, source_schema, zip_manifest}
    with tempfile.TemporaryDirectory(prefix="receipt-", dir=replay.GENERATED) as directory:
        replay.ROOT = Path(directory)
        replay.GENERATED = replay.ROOT / "generated"
        replay.GENERATED.mkdir()
        replay.CORE = replay.ROOT / "modules/💼️stdio-office/semio_hub_stdio_office_component.core.wasm"
        replay.CORE.parent.mkdir(parents=True)
        replay.CORE.with_name("🌉️bridge.js").write_bytes(b"bridge")
        replay.CORE.with_name("semio_hub_stdio_office_component.js").write_bytes(b"component js")
        replay.CORE.write_bytes(b"fixture browser core")
        descriptor_path = replay.CORE.with_name("🛂️.descriptor.semio")
        descriptor_path.write_bytes(b"fixture compact descriptor")
        receipt = {"semanticDescriptorSha256": replay.digest(descriptor_path), "pluginId": "stdio-office", "packageId": "semio:stdio-office", "profile": "prototype", "target": "wasm32-wasip2", "sourceTreeDigest": "fixture", "provenanceSha256": "2" * 64, "wasmSha256": sha256(b"fixture-component").hexdigest()}
        rows = []
        for relative in sorted(source_paths):
            source = replay.ROOT / relative
            source.parent.mkdir(parents=True, exist_ok=True)
            source.write_text(relative, encoding="utf-8")
            rows.append([relative, replay.digest(source)])
        surfaces = {
            "packageId": "semio:stdio-office",
            "manifest": {
                "pluginId": "stdio-office",
                "apps": [{"id": "test-editor", "dialect": {"kind": "test"}, "role": "editor"}],
                "capabilities": ["write"],
                "hostedArtifactKinds": [{"id": "test", "owner": "stdio"}],
            },
            "activationEvents": [{"onArtifactKind": {"kind": "test"}}],
            "capabilityRequests": ["write"],
        }
        published = replay.CORE.with_name("🔣️.json")
        expected = replay.ROOT / composition / extension / "🧩️component/🔣️.json"
        for path in (published, expected):
            path.write_text(json.dumps(surfaces), encoding="utf-8")
        receipt_path = replay.CORE.with_name("🧾️receipt.json")
        sources_path = replay.CORE.with_name("🧾️sources.json")
        entry_path = replay.CORE.with_name("🧾️transpile.json")
        producer = None

        def write_browser():
            path = replay.CORE.parent.parent / ".r" / replay.CORE.parent.name / "receipt.json"
            path.parent.mkdir(parents=True, exist_ok=True)
            identity = {"owner": f"{replay.OFFICE}/🧩️component/📦️packages/🦀️rust/Cargo.toml:browser", "plugin": "stdio-office", "package": "semio-hub-stdio-office-component", "profile": "prototype", "sourceTreeDigest": receipt["sourceTreeDigest"], "provenanceSha256": receipt["provenanceSha256"], "sourceCutDigest": "3" * 64}
            files = sorted((file for file in replay.CORE.parent.rglob("*") if file.is_file()), key=lambda file: file.relative_to(replay.CORE.parent).as_posix().encode())
            roster = [{"path": file.relative_to(replay.CORE.parent).as_posix(), "bytes": file.stat().st_size, "sha256": replay.digest(file)} for file in files]
            path.write_text(json.dumps({"version": 1, "identity": identity, "files": roster}, ensure_ascii=False) + "\n", encoding="utf-8")

        def write_producer(entry):
            entry_path.write_text(json.dumps({**producer, "componentReceiptSha256": replay.digest(receipt_path), "transpile": entry}), encoding="utf-8")
            write_browser()

        def write_inventory(records):
            data = json.dumps(records, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
            receipt["sourceTreeDigest"] = sha256(data).hexdigest()
            receipt_path.write_text(json.dumps(receipt), encoding="utf-8")
            sources_path.write_text(json.dumps({"sourceTreeDigest": receipt["sourceTreeDigest"], "rows": records}), encoding="utf-8")
            if producer is not None:
                write_producer(stage_entry)

        write_inventory(rows)
        producer = {"version": 1, "profile": "prototype", "optimized": [], "rawComponentSha256": receipt["wasmSha256"], "strippedComponentSha256": "7" * 64}
        stage_key = {"stage": "transpile", "schemaVersion": 3, "inputs": {"component": producer["strippedComponentSha256"]}, "tools": {"base": "semio_hub_stdio_office_component"}}
        stage_digest = sha256(json.dumps(stage_key, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode()).hexdigest()
        stage_entry = {"key": stage_key, "digest": stage_digest, "files": [{"path": replay.CORE.name, "sha256": replay.digest(replay.CORE), "bytes": replay.CORE.stat().st_size}]}
        write_producer(stage_entry)
        evidence = replay.publication_evidence()
        for altered in ({**stage_entry, "files": [{**stage_entry["files"][0], "sha256": "0" * 64}]}, {**stage_entry, "files": [{**stage_entry["files"][0], "bytes": 1}]}, {**stage_entry, "files": stage_entry["files"] * 2}, {**stage_entry, "key": {**stage_key, "inputs": {"component": "unrelated"}}}):
            write_producer(altered)
            try:
                replay.publication_evidence()
            except RuntimeError as error:
                assert "transpile" in str(error), error
            else:
                raise AssertionError("unbound browser core accepted")
        write_producer(stage_entry)
        entry_path.unlink()
        write_browser()
        try:
            replay.publication_evidence()
        except RuntimeError as error:
            assert "transpile" in str(error), error
        else:
            raise AssertionError("missing transpile receipt accepted")
        write_producer(stage_entry)
        assert evidence["office_assembly_sources"] == 10
        assert evidence["registered_apps"] == 1
        assert evidence["descriptor_sha256"] == receipt["semanticDescriptorSha256"]
        assert evidence["required_omissions"] == evidence["changed"] == evidence["missing"] == []
        invalid_rows = ([*rows, rows[0]], sorted([*rows, ["../unsealed.rs", "6" * 64]]), sorted([*rows, ["bad-digest.rs", "7"]]), list(reversed(rows)))
        for invalid in invalid_rows:
            write_inventory(invalid)
            try:
                replay.publication_evidence()
            except RuntimeError as error:
                assert "canonical source rows" in str(error), error
            else:
                raise AssertionError("invalid source rows accepted")
        write_inventory(rows)
        manifest = "Cargo.toml"
        probe = ".cargo/config.toml"
        (replay.ROOT / manifest).write_bytes(b"fixture Cargo manifest")
        invocation_rows = sorted([*rows, [manifest, replay.digest(replay.ROOT / manifest)], [probe, None]])
        write_inventory(invocation_rows)
        assert replay.publication_evidence()["changed"] == []
        (replay.ROOT / manifest).write_bytes(b"changed Cargo manifest")
        probe_path = replay.ROOT / probe
        probe_path.mkdir(parents=True)
        assert set(replay.publication_evidence()["changed"]) == {manifest, probe}
        write_inventory([[path, None if path == zip_codec else value] for path, value in rows])
        assert replay.publication_evidence()["required_omissions"] == [zip_codec]
        verify_replay_admission(replay, evidence["core_sha256"], admitted=False)
        write_inventory(rows)
        inventory = json.loads(sources_path.read_text(encoding="utf-8"))
        sources_path.write_text(json.dumps({**inventory, "rows": sorted([*rows, ["unbound-source.rs", "6" * 64]])}), encoding="utf-8")
        try:
            replay.publication_evidence()
        except RuntimeError as error:
            assert "source inventory rows" in str(error), error
        else:
            raise AssertionError("altered inventory accepted under the original source digest")
        sources_path.write_text(json.dumps(inventory), encoding="utf-8")
        write_browser()
        replay.GENERATED = replay.ROOT / "generated"
        verify_replay_admission(replay, evidence["core_sha256"], admitted=True)
        (replay.ROOT / "🗑️generated").mkdir()
        verify_build_wrapper(replay.ROOT, evidence)
        sealed = replay.ROOT / "sealed"
        for name in [str(expected.relative_to(replay.ROOT)), *(row[0] for row in rows)]:
            path = sealed / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes((replay.ROOT / name).read_bytes())
        write_inventory([row for row in rows if row[0] != office_manifest])
        without_manifest = replay.publication_evidence()
        assert without_manifest["required_manifest_omissions"] == [office_manifest]
        with patch.object(sys, "argv", ["xlsx-replay.py", "--publication-check"]), redirect_stdout(StringIO()):
            try:
                replay.main()
            except SystemExit as error:
                assert "required Cargo manifests" in str(error), error
            else:
                raise AssertionError("live acceptance allowed an omitted crate manifest")
        checkout_check = ["xlsx-replay.py", "--publication-check", "--sealed-source-root", str(sealed)]
        with patch.object(sys, "argv", [*checkout_check, "--sealed-source-tree", without_manifest["source_tree_sha256"]]), redirect_stdout(StringIO()):
            replay.main()
        write_inventory([row for row in rows if row[0] != route_source])
        without_route = replay.publication_evidence()
        assert without_route["required_retained_omissions"] == [route_source]
        with patch.object(sys, "argv", ["xlsx-replay.py", "--publication-check"]), redirect_stdout(StringIO()):
            try:
                replay.main()
            except SystemExit as error:
                assert "required retained Store source" in str(error), error
            else:
                raise AssertionError("live acceptance allowed an omitted retained Store routing source")
        with patch.object(sys, "argv", [*checkout_check, "--sealed-source-tree", without_route["source_tree_sha256"]]), redirect_stdout(StringIO()):
            replay.main()
        write_inventory(rows)
        live_dependency = replay.ROOT / zip_codec
        live_dependency.write_bytes(b"edited after capture")
        assert replay.publication_evidence()["changed"] == [zip_codec]
        check = ["xlsx-replay.py", "--publication-check", "--sealed-source-root", str(sealed), "--sealed-source-tree"]
        with patch.object(sys, "argv", [*check, evidence["source_tree_sha256"]]), redirect_stdout(StringIO()) as output:
            replay.main()
            assert json.loads(output.getvalue()) == evidence
        replay_argv = [
            "xlsx-replay.py", "--core-sha256", evidence["core_sha256"], "--profile", "strict",
            "--sealed-source-root", str(sealed), "--sealed-source-tree", evidence["source_tree_sha256"],
        ]
        expected.write_text('{"manifest":{"apps":[]}}', encoding="utf-8")
        replay.BROWSER_PIN = None
        with patch.object(sys, "argv", replay_argv), patch.object(replay, "execute") as execute:
            replay.main()
            execute.assert_called_once()
        expected.write_text(json.dumps(surfaces), encoding="utf-8")
        for tree, cause in (("9" * 64, "requested sealed source tree"), (evidence["source_tree_sha256"], "requested sealed checkout")):
            (sealed / zip_codec).write_bytes(b"edited in captured checkout")
            with patch.object(sys, "argv", [*check, tree]), redirect_stdout(StringIO()):
                try:
                    replay.main()
                except SystemExit as error:
                    assert cause in str(error), error
                else:
                    raise AssertionError("incorrect sealed checkout was accepted")
        live_dependency.write_text(zip_codec, encoding="utf-8")
        verify_sealed_wrapper(replay.ROOT, evidence)
        verify_batched_inputs(replay, replay.ROOT)
        verify_storage_link(replay, replay.ROOT)
        verify_signal_stops_process(replay, replay.ROOT)
        source = replay.ROOT / "shared.xlsx"
        source.write_bytes(b"independent fixture")
        retained = replay.snapshot_inputs("strict", [("pool", source), ("escaped-shared-text", source)], replay.ROOT)
        assert retained[0][1] == retained[1][1] != source
        source.unlink()
        assert retained[1][1].read_bytes() == b"independent fixture"
        for dependency in (zip_codec, zip_owner, source_schema, zip_manifest):
            source = replay.ROOT / dependency
            source.write_bytes(b"updated")
            assert replay.publication_evidence()["changed"] == [dependency]
            verify_replay_admission(replay, evidence["core_sha256"], admitted=False)
            source.write_text(dependency, encoding="utf-8")
        write_inventory([row for row in rows if row[0] != zip_codec])
        assert replay.publication_evidence()["required_omissions"] == [zip_codec]
        verify_replay_admission(replay, evidence["core_sha256"], admitted=False)
        write_inventory(rows)
        family = f"{composition}/{apps}/📊️xlsx/🪪️registration/🦀️.rs"
        (replay.ROOT / family).write_bytes(b"updated")
        assert replay.publication_evidence()["changed"] == [family]
        verify_replay_admission(replay, evidence["core_sha256"], admitted=False)
        write_inventory([row for row in rows if row[0] != family])
        assert replay.publication_evidence()["required_omissions"] == [family]
        verify_replay_admission(replay, evidence["core_sha256"], admitted=False)
        for field in ("packageId", "profile", "target"):
            receipt_path.write_text(json.dumps({**receipt, field: "unrelated"}), encoding="utf-8")
            try:
                replay.publication_evidence()
            except RuntimeError as error:
                assert "receipt" in str(error)
            else:
                raise AssertionError(f"mismatched receipt {field} was accepted")
        receipt_path.write_text(json.dumps(receipt), encoding="utf-8")
        descriptor_path.write_bytes(b"unrelated compact descriptor")
        try:
            replay.publication_evidence()
        except RuntimeError as error:
            assert "descriptor digest" in str(error)
        else:
            raise AssertionError("unbound compact descriptor accepted")
        descriptor_path.write_bytes(b"fixture compact descriptor")
        surfaces["manifest"]["apps"].clear()
        published.write_text(json.dumps(surfaces), encoding="utf-8")
        try:
            replay.publication_evidence()
        except RuntimeError as error:
            assert "registered surfaces" in str(error)
        else:
            raise AssertionError("missing registered app accepted")
    print("Office assembly coverage, current source comparison, missing sources, receipt identity, and materialized descriptor checks passed")


if __name__ == "__main__":
    main()
