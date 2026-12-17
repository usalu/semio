"""🔎 Compare the selected Repo binary's authored graph contracts with live source."""

import hashlib
import json
import mmap
from pathlib import Path

root = Path(__file__).resolve().parents[7]
installation = Path.home() / ".local/share/semio/repo"
pointer = json.loads((installation / "current.json").read_bytes())
generation = pointer["generation"]
assert len(generation) == 64 and all(char in "0123456789abcdef" for char in generation)
payload = installation / "g" / generation / "repo"
graph_worker = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/📖️documents/📡️worker/🔣️.json"
worker = graph_worker.read_bytes()
storage = (root / json.loads(worker)["definitions"]["Ingress"]["const"]["storageSchema"]).read_bytes()
storage_id = json.loads(storage)["$id"].encode()
marker = b'{\n  "$schema":'
decoder = json.JSONDecoder()

with payload.open("rb") as file, mmap.mmap(file.fileno(), 0, access=mmap.ACCESS_READ) as binary:
    installed = []
    offset = binary.find(storage_id)
    while 0 <= offset:
        start = binary.rfind(marker, max(0, offset - 512), offset)
        if start >= 0:
            text = bytes(binary[start:start + 32_768]).decode("utf-8", errors="replace")
            try:
                document, end = decoder.raw_decode(text)
            except json.JSONDecodeError:
                pass
            else:
                if document.get("$id", "").encode() == storage_id:
                    installed.append((document, text[:end].encode()))
        offset = binary.find(storage_id, offset + len(storage_id))
    assert installed, "Installed backend declaration was not recovered"
    ids = lambda j: [row["id"] for row in j["definitions"]["Protocol"]["const"]["backends"]]
    print(json.dumps({
        "generation": generation,
        "workerExact": binary.find(worker) >= 0,
        "liveStorageExact": binary.find(storage) >= 0,
        "liveStorageSha256": hashlib.sha256(storage).hexdigest(),
        "liveBackends": ids(json.loads(storage)),
        "embeddedStorage": [{"sha256WithoutFinalNewline": hashlib.sha256(blob).hexdigest(),
                             "backends": ids(document)} for document, blob in installed],
    }))
