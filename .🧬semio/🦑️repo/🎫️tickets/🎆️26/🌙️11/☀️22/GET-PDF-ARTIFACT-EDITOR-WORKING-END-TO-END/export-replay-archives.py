"""🗃️ Writes stored browser records as files for the differential test of the replay: per case the `archive` field of every
IndexedDB record of the run, unchanged (`record-<n>.bin`), the edited document's record again as `archive.bin` with its genesis
and history split out, and a `manifest.json`. All runs are fresh browser profiles that opened generated test files.

usage: export-replay-archives.py <generated folder> [<case>=<run>/<dump.json>[:<genesis bytes>] ...]
Dumps are either `key -> base64` (older runs) or `[{key, schema, generation, archive}]` (`records-*.json`, written at every session end).
@see ./compare-reload.ts"""
import base64, hashlib, json, pathlib, sys

exec(pathlib.Path(__file__).with_name("history-records.py").read_text().split("found = {}")[0])

DEFAULTS = ["edits-20=profile71/stored-20.json", "edits-70=profile71/stored-70.json", "edits-140=profile71/stored-140.json",
            "edits-140-checkin=confirm/stored-end-140-checked-in.json", "edits-320-undo-redo=many2/stored-320.json",
            "redaction=r63-recheck2/storage-redaction-after.json:1714", "picture-removed=r63-recheck2/storage-picture-after.json:53379",
            "page-200-opened=wide3/stored-after.json"]
PREFIX = "semio.backbone/documents/"


def rows(path):
    data = json.load(open(path))
    if isinstance(data, list):
        return [(row["key"], row.get("schema"), row.get("generation"), base64.b64decode(row["archive"])) for row in data]
    return [(key[len(PREFIX):-len(".archive")], None, None, base64.b64decode(value)) for key, value in data.items() if key.startswith(PREFIX) and key.endswith(".archive")]


def parse(data):
    assert data[0] == 1, "not a document archive"
    length, at = varint(data, 1)
    genesis, at = data[at:at + length], at + length
    length, at = varint(data, at)
    history, at = data[at:at + length], at + length
    members, at = varint(data, at)
    return genesis, history, members


generated = pathlib.Path(sys.argv[1])
for spec in sys.argv[2:] or DEFAULTS:
    case, source = spec.split("=", 1)
    source, _, size = source.partition(":")
    if not (generated / source).is_file():
        print(case, "NOT KEPT", source)
        continue
    held, documents = [], []
    for key, schema, generation, data in rows(generated / source):
        folder, _, document = key.partition("\0")
        genesis, history, members = parse(data)
        kinds = frames(history)[0] if history else {}
        row = {"folder": folder, "documentId": document, "schema": schema, "generation": generation, "bytes": len(data), "sha256": hashlib.sha256(data).hexdigest(),
               "genesisBytes": len(genesis), "historyBytes": len(history), "members": members, "records": sum(kinds.values()), "kinds": {str(kind): count for kind, count in sorted(kinds.items())}}
        held.append((row, data, genesis, history))
        if "/local-documents/" in folder and (not size or len(genesis) == int(size)):
            documents.append(len(held) - 1)
    if not documents:
        print(case, "NO DOCUMENT in", source)
        continue
    target = max(documents, key=lambda index: (held[index][0]["records"], held[index][0]["genesisBytes"]))
    out = generated / "replay-archives" / case
    out.mkdir(parents=True, exist_ok=True)
    for index, (row, data, genesis, history) in enumerate(held):
        row["file"] = f"record-{index}.bin"
        (out / row["file"]).write_bytes(data)
    row, data, genesis, history = held[target]
    for name, part in (("archive", data), ("genesis", genesis), ("history", history)):
        (out / f"{name}.bin").write_bytes(part)
    (out / "manifest.json").write_text(json.dumps({"case": case, "origin": source, "catalogSchema": "s.stdio.pdf@1.7 editor, engine of that run", "target": row, "records": [entry[0] for entry in held]}, indent=1))
    print(case, row["documentId"], "archive", row["bytes"], "genesis", row["genesisBytes"], "history", row["historyBytes"], "records", row["records"], row["kinds"], row["sha256"][:16])
