"""🧾 Exercise Office publication evidence using deterministic fixture digests."""

from hashlib import sha256
import importlib.util
import json
from pathlib import Path
import runpy
from subprocess import CompletedProcess
import sys
import tempfile
from unittest.mock import patch


TICKET = Path(__file__).resolve().parent
SOURCES = ("🌎️hub/🧩️compositions/🗄️stdio", "🧩️extensions/💼️office", "🗃️apps")
FAMILIES = ("📝️docx", "📽️pptx", "📊️xlsx", "📰️idml")


def verify_replay_admission(replay, digest, *, admitted):
    """🚦 Exercise the direct replay entry point before any browser work."""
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
    for witness_status, commands, reason in ((1, 2, "publication check failed"), (0, 3, 0)):
        build = CompletedProcess([], 0)
        witness = CompletedProcess([], witness_status, json.dumps(evidence), "")
        browser = CompletedProcess([], 0)
        with patch.object(sys, "argv", [str(script), str(ticket), "fixture-build.log"]), patch("subprocess.run", side_effect=[build, witness, browser]) as run:
            try:
                runpy.run_path(str(script), run_name="__main__")
            except SystemExit as error:
                if isinstance(reason, str):
                    assert reason in str(error), error
                else:
                    assert error.code == reason, error
            else:
                raise AssertionError("build wrapper did not return a verdict")
            assert run.call_count == commands
            if witness_status == 0:
                command = run.call_args.args[0]
                assert command[command.index("--sealed-source-tree") + 1] == evidence["source_tree_sha256"]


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
    source_paths = replay.REQUIRED_SOURCES | partition_sources | {zip_codec, zip_owner}
    with tempfile.TemporaryDirectory(prefix="receipt-", dir=replay.GENERATED) as directory:
        replay.ROOT = Path(directory)
        replay.CORE = replay.ROOT / "semio_hub_stdio_office_component.core.wasm"
        replay.CORE.write_bytes(b"fixture browser core")
        descriptor_path = replay.CORE.with_name("🛂️.descriptor.semio")
        descriptor_path.write_bytes(b"fixture compact descriptor")
        receipt = {"semanticDescriptorSha256": replay.digest(descriptor_path), "pluginId": "stdio-office", "packageId": "semio:stdio-office", "profile": "prototype", "target": "wasm32-wasip2", "sourceTreeDigest": "fixture", "wasmSha256": sha256(b"fixture-component").hexdigest()}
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

        def write_producer(entry):
            entry_path.write_text(json.dumps({**producer, "componentReceiptSha256": replay.digest(receipt_path), "transpile": entry}), encoding="utf-8")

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
        inventory = json.loads(sources_path.read_text(encoding="utf-8"))
        sources_path.write_text(json.dumps({**inventory, "rows": [*rows, ["unbound-source.rs", "6" * 64]]}), encoding="utf-8")
        try:
            replay.publication_evidence()
        except RuntimeError as error:
            assert "source inventory rows" in str(error), error
        else:
            raise AssertionError("altered inventory accepted under the original source digest")
        sources_path.write_text(json.dumps(inventory), encoding="utf-8")
        replay.GENERATED = replay.ROOT / "generated"
        verify_replay_admission(replay, evidence["core_sha256"], admitted=True)
        (replay.ROOT / "🗑️generated").mkdir()
        verify_build_wrapper(replay.ROOT, evidence)
        source = replay.ROOT / "shared.xlsx"
        source.write_bytes(b"independent fixture")
        retained = replay.snapshot_inputs("strict", [("pool", source), ("escaped-shared-text", source)], replay.ROOT)
        assert retained[0][1] == retained[1][1] != source
        source.unlink()
        assert retained[1][1].read_bytes() == b"independent fixture"
        for dependency in (zip_codec, zip_owner):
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
