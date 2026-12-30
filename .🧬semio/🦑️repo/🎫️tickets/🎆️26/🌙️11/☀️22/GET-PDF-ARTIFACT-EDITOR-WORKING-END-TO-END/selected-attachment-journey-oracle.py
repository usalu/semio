"""📎 Creates and independently verifies selected-download browser fixtures."""
import hashlib
import json
import sys
from pathlib import Path

import pymupdf
import pypdf

ROWS = json.loads(Path(__file__).with_name("selected-attachment-journey-vectors.json").read_text())


def payload(row):
    return bytes((i * 17 + (i // 4096) * 29 + row["seed"]) % 256 for i in range(row["bytes"]))


def sha(body):
    return hashlib.sha256(body).hexdigest()


def fixture_rows(mode):
    """🧩 Returns the selected attachment cohort for one isolated browser run."""
    if mode == "full":
        return ROWS
    if mode == "small":
        return [row for row in ROWS if row["id"] in {"neighbor", "empty"}]
    raise ValueError(f"unknown selected attachment mode: {mode}")


def inspect(path, mode="full"):
    expected = {row["key"]: row for row in fixture_rows(mode)}
    with pymupdf.open(path) as document:
        assert len(document) == 1
        assert set(document.embfile_names()) == set(expected)
        native = {
            key: (document.embfile_info(key)["filename"], document.embfile_get(key))
            for key in document.embfile_names()
        }
    reader = pypdf.PdfReader(path, strict=True)
    assert len(reader.pages) == 1
    names = reader.trailer["/Root"]["/Names"]["/EmbeddedFiles"]["/Names"]
    entries = {str(names[index]): names[index + 1].get_object() for index in range(0, len(names), 2)}
    assert len(names) == len(expected) * 2 and set(entries) == set(expected)
    evidence = []
    for key, row in expected.items():
        data = payload(row)
        filespec = entries[key]
        other = filespec["/EF"]["/F"].get_object().get_data()
        assert native[key] == (row["filename"], data)
        assert str(filespec["/F"]) == row["filename"] and other == data
        evidence.append({
            "id": row["id"], "filename": row["filename"], "keyBytes": len(key.encode("utf8")),
            "bytes": len(data), "sha256": sha(data),
        })
    return {"readers": ["pymupdf", "pypdf"], "sourceSha256": sha(path.read_bytes()), "attachments": evidence}


def fixture(folder, mode="full"):
    folder.mkdir(parents=True, exist_ok=True)
    target = folder / "source.pdf"
    with pymupdf.open() as document:
        page = document.new_page(width=280, height=200)
        page.insert_text((20, 28), "Attachment export proof")
        for row in fixture_rows(mode):
            document.embfile_add(row["key"], payload(row), filename=row["filename"], desc=row["token"])
        document.save(target)
    return inspect(target, mode)


def verify(identity, path):
    row, = [candidate for candidate in ROWS if candidate["id"] == identity]
    data = path.read_bytes()
    assert data == payload(row), identity
    return {"id": identity, "filename": row["filename"], "bytes": len(data), "sha256": sha(data)}


def reconcile(folder, mode="full"):
    """🔗 Verifies both locale verdicts against the exact saved fixtures and downloads."""
    root = folder.resolve(strict=True)

    def file(relative):
        path = root / relative
        resolved = path.resolve(strict=True)
        if resolved != path or not resolved.is_file():
            raise ValueError(f"unowned evidence file: {relative}")
        return resolved

    actual = json.loads(file("journey.json").read_text())
    reports = []
    available = {row["id"] for row in fixture_rows(mode)}
    order = tuple(identity for identity in ("neighbor", "empty", "long") if identity in available)
    for language in ("en", "de"):
        title = language + (": selected attachment small and empty files" if mode == "small" else ": selected attachment long identity, empty and neighboring files")
        candidates = [row for row in actual if row.get("step") == title]
        if len(candidates) != 1 or candidates[0].get("pass") is not True:
            raise ValueError(f"{language}: selected download verdict is missing, repeated or failed")
        evidence = candidates[0]["evidence"]
        source = inspect(file(f"{language}-selected-attachment/source.pdf"), mode)
        save = inspect(file(f"{language}-selected-original.pdf"), mode)
        if evidence.get("phase") != "complete" or evidence.get("source") != source or evidence.get("save") != save:
            raise ValueError(f"{language}: source or Save does not match the observed evidence")
        if source["attachments"] != save["attachments"]:
            raise ValueError(f"{language}: Save changed attachments")
        downloads = evidence["downloads"]
        if tuple(row["id"] for row in downloads) != order:
            raise ValueError(f"{language}: missing or misordered attachment results")
        for recorded in downloads:
            identity = recorded["id"]
            observed = verify(identity, file(f"{language}-selected-attachment/{identity}.bin"))
            if any(recorded.get(key) != value for key, value in observed.items()):
                raise ValueError(f"{language}: {identity} download evidence differs from file")
            receipt = recorded["delivery"]
            pages = receipt["deliveryPages"]
            minimum = max(1, (observed["bytes"] + 4095) // 4096)
            if (receipt["outputPort"] != "pdf.attachment" or receipt["reason"] != "delivery-complete"
                    or receipt["deliveryBytes"] != str(observed["bytes"])
                    or type(pages) is not int or not minimum <= pages <= 32769
                    or type(receipt["elapsedMs"]) not in (int, float)
                    or not 0 <= receipt["elapsedMs"] < float("inf")):
                raise ValueError(f"{language}: {identity} selected delivery receipt is invalid")
        reports.append({"locale": language, "sourceSha256": source["sourceSha256"], "savedSha256": save["sourceSha256"], "downloads": downloads})
    return {"schema": "semio.pdf.selected-attachment-evidence/v1", "mode": mode, "reports": reports}


if __name__ == "__main__":
    command, *args = sys.argv[1:]
    if command == "fixture":
        result = fixture(Path(args[0]), *args[1:])
    elif command == "inspect":
        result = inspect(Path(args[0]), *args[1:])
    elif command == "download":
        result = verify(args[0], Path(args[1]))
    elif command == "reconcile":
        result = reconcile(Path(args[0]), *args[1:])
    else:
        raise SystemExit("unknown selected attachment fixture command")
    print(json.dumps(result))
