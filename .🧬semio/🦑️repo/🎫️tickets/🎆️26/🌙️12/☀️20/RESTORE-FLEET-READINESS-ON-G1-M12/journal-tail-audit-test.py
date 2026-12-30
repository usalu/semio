"""🧪 Exercise cursor, published-boundary and missing-segment behavior on scratch data."""

import importlib.util
import json
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch

file = Path(__file__)
spec = importlib.util.spec_from_file_location("journal_tail", file.with_name("journal-tail-audit.py"))
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
origin = "g1-test"
base = "1798000000000-000000-g1-test"
latest = "1798000001000-000000-g1-test"


def event(path, stamp):
    """📝 Provide one canonical native put line."""
    doc = dict(version=1, operation="put", path=path, hlc=stamp, sha256="a" * 64, bytes=7, executable=False, base=None)
    return json.dumps(doc).encode() + b"\n"


with TemporaryDirectory(dir=file.parent / "🗑️generated") as directory:
    roots = Path(directory)
    member = roots / origin
    segments = member / "segments"
    segments.mkdir(parents=True)
    old = event("sample.ts", base)
    new = event("sample.ts", latest)
    segment = segments / "000000000001.jsonl"
    segment.write_bytes(old + new + event("unpublished.ts", latest))
    head = dict(version=1, segment=1, bytes=len(old + new), events=2, hlc=latest)
    (member / "head.json").write_text(json.dumps(head))
    starts = {origin: {"segment": 1, "bytes": len(old)}}
    targets = {"sample.ts", "unpublished.ts"}
    result = module.scan(roots, starts, targets)
    assert result["stable_double_read"] and result["bytes"] == len(new) and result["events"] == 1
    assert set(result["matches"]) == {"sample.ts"}
    assert result["matches"]["sample.ts"][0]["event"]["hlc"] == latest
    frozen = module.heads(roots)
    with patch.object(module, "heads", side_effect=[frozen, {}]):
        assert not module.scan(roots, starts, targets)["stable_double_read"]
    for bad in ({"segment": 1, "bytes": len(old) - 1}, {"segment": 0, "bytes": 0}):
        try:
            module.scan(roots, {origin: bad}, targets)
        except (ValueError, FileNotFoundError):
            pass
        else:
            raise AssertionError("an invalid or missing boundary was accepted")
print("journal tail fixture passed")
