import json
import sys
from pathlib import Path
from zipfile import ZipFile

archive_path, fixtures = map(Path, sys.argv[1:])
edits = json.loads((fixtures / "sia-preservation.json").read_text(encoding="utf-8"))
amount = json.loads((fixtures / "sia-reimport.json").read_text(encoding="utf-8"))

with ZipFile(archive_path) as archive:
    assert archive.testzip() is None
    wire = archive.read("SIAFILE.e1s")
    assert wire.startswith(b"\xef\xbb\xbf") and b"\r" not in wire
    rows = wire.decode("utf-8-sig").splitlines()
    assert rows[0][92:122].strip() == edits["projectTitle"]
    assert rows[-1][92:122].strip() == edits["projectTitle"]
    assert int(rows[-1][45:58]) == len(rows)
    bidder, = (row for row in rows if row.startswith("G") and row[41:42] == "6" and row[60:61] == "A")
    position = [row for row in rows if row.startswith(bidder[:13])]
    assert [row[92:] for row in position if row[41] == "2"] == [edits["positionTitle"]]
    assert [row[92:] for row in position if row[41] == "3"] == edits["description"]
    assert [row[58:60].strip() for row in position if row[41] == "5"] == [edits["unit"]]
    assert bidder[74:] == "   "
    assert int(bidder[44:58]) / 1000 == amount["quantity"]
    assert int(bidder[61:74]) / 100 == amount["nextPrice"]
    native = json.loads(archive.comment.decode("ascii").split("\n", 1)[1])
    assert native["client"] == amount["client"]
    assert native["items"][1]["id"] == "original-stable-id"
    assert native["items"][1]["description"] == "\n".join(edits["description"])
    assert archive.read(edits["attachment"]).decode("utf-8") == edits["attachmentText"]
