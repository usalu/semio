"""🧪 Checks selected attachment evidence on actual synthetic PDFs and payloads."""
import copy
import importlib.util
import json
import shutil
import tempfile
from pathlib import Path

root = Path(__file__).parent
spec = importlib.util.spec_from_file_location("selected_attachment_oracle", root / "selected-attachment-journey-oracle.py")
oracle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(oracle)
cases = json.loads((root / "selected-attachment-proof-cases.json").read_text())

def session_fixtures(original, mode):
    """🧪 Builds source, retained Save and exact attachment downloads for each locale."""
    expected = []
    for language in ("en", "de"):
        folder = original / f"{language}-selected-attachment"
        source = oracle.fixture(folder, mode)
        shutil.copyfile(folder / "source.pdf", original / f"{language}-selected-original.pdf")
        downloads = []
        for identity in (("neighbor", "empty") if mode == "small" else ("neighbor", "empty", "long")):
            row, = [item for item in oracle.ROWS if item["id"] == identity]
            payload = folder / f"{identity}.bin"
            payload.write_bytes(oracle.payload(row))
            evidence = oracle.verify(identity, payload)
            pages = max(1, (evidence["bytes"] + 4095) // 4096)
            evidence["delivery"] = {"outputPort":"pdf.attachment","reason":"delivery-complete","deliveryPages":pages,"deliveryBytes":str(row["bytes"]),"elapsedMs":1}
            downloads.append(evidence)
        title = language + (": selected attachment small and empty files" if mode == "small" else ": selected attachment long identity, empty and neighboring files")
        expected.append({"step":title,"pass":True,"evidence":{"phase":"complete","source":source,"save":source,"downloads":downloads}})
    return expected


with tempfile.TemporaryDirectory(dir=root / "🗑️generated", prefix="attachment-controls-") as work:
    anchor = Path(work)
    original = anchor / "valid"
    expected = session_fixtures(original, "full")
    small = anchor / "small"
    small_verdict = session_fixtures(small, "small")
    (small / "journey.json").write_text(json.dumps(small_verdict))
    proof = oracle.reconcile(small, "small")
    assert proof["mode"] == "small"
    assert [[item["id"] for item in entry["downloads"]] for entry in proof["reports"]] == [["neighbor","empty"], ["neighbor","empty"]]
    try:
        oracle.reconcile(small, "full")
    except ValueError:
        pass
    else:
        raise AssertionError("small run was accepted as full")

    for row in cases:
        test = row["caseId"]
        area = anchor / test
        shutil.copytree(original, area)
        recorded = copy.deepcopy(expected)
        evidence = recorded[0]["evidence"]
        downloads = evidence["downloads"]
        folder = area / "en-selected-attachment"
        if test == "wrong_locale_file":
            evidence["source"] = recorded[1]["evidence"]["source"]
            evidence["source"]["sourceSha256"] = "0" * 64
        elif test == "missing_locale":
            recorded.pop()
        elif test == "unreconciled_save":
            evidence["save"]["attachments"] = []
        elif test == "file_changed":
            (folder / "neighbor.bin").write_bytes(b"changed")
        elif test == "wrong_delivery_port":
            downloads[0]["delivery"]["outputPort"] = "pdf.document"
        elif test == "wrong_delivery_bytes":
            downloads[1]["delivery"]["deliveryBytes"] = "73"
        elif test == "insufficient_pages":
            downloads[2]["delivery"]["deliveryPages"] -= 1
        elif test == "traversing_id":
            downloads[2]["id"] = "../long"
        elif test == "repeated_verdict":
            recorded.append(recorded[0])
        elif test == "bad_elapsed":
            downloads[0]["delivery"]["elapsedMs"] = -1
        elif test == "no_empty_file":
            (folder / "empty.bin").unlink()
        elif test != "both_locales":
            raise ValueError(f"Unknown control: {test}")
        (area / "journey.json").write_text(json.dumps(recorded))
        try:
            proof = oracle.reconcile(area)
        except (ValueError, AssertionError, FileNotFoundError):
            assert not row["accept"], test
        else:
            assert row["accept"], test
            assert [entry["locale"] for entry in proof["reports"]] == ["en","de"]

print(f"{len(cases)+2} bilingual selected attachment evidence controls passed")
