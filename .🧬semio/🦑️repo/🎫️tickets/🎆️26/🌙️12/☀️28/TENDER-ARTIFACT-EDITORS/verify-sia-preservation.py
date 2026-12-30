from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile
import sys


def fixture(work, e1s):
    body = e1s.read_bytes()
    body = body.replace(b"0000000000013", b"0000000000014")
    body = body.replace(
        b"Z050326",
        b"X999           01                        5                                                  docs/annex.bin\r\nZ050326",
    )
    with ZipFile(work / "preserve-original.crbx", "w", compression=ZIP_DEFLATED) as archive:
        archive.comment = b"Original\xff ZIP comment"
        archive.writestr("offering.e1s", body)
        archive.writestr("docs/annex.bin", bytes(range(256)) * 15)


def verify(work):
    with (
        ZipFile(work / "preserve-original.crbx") as original,
        ZipFile(work / "preserve-edited.crbx") as edited,
    ):
        assert edited.testzip() is None
        assert original.namelist() == edited.namelist()
        assert edited.comment == original.comment
        assert edited.read("docs/annex.bin") == original.read("docs/annex.bin")
        before = original.read("offering.e1s")
        assert edited.read("offering.e1s") == before.replace(
            b"+0000000012345  F+000000001985",
            b"+0000000004250  F+000000003170",
        )
    print("Independent ZIP reader verified binary comment, attachment and byte-exact E1S differences.")


work = Path(sys.argv[2])
if sys.argv[1] == "fixture":
    fixture(work, Path(sys.argv[3]))
else:
    verify(work)
