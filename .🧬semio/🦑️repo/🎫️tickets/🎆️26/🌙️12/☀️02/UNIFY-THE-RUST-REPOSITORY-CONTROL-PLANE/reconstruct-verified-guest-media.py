"""🐧 Recover historical boot media only on an exact recorded capsule digest."""
import gzip
import hashlib
from itertools import permutations
import json
from pathlib import Path
import shutil
import sys
import tempfile

sys.dont_write_bytecode=True
from guest_capsule_archive import GENERATED, STORE, parts, publish, sha

ROUTES = GENERATED / "routes"
CONTROL = "6eb4b878316c"
EMBEDDED = {
    CONTROL: (2232963, 2086204),
    "99f03212fd14": (4103734, 2223696),
    "cfc0b5c09aaf": (2316624, 2170685),
}
UPDATE_ARCHIVE = "4af4ced67c78ce643c8c6e7ef275311071d9ab83d5221fc9f1e588d48a2e130b"
BEGIN_SCHEDULER = "integrated-release/native-graph-route-expectations.json"
OWNER_ASSETS = ("🗓️scheduler", "🌡️host-capacity", "🧷️format-stamps")
BLOCK = 1 << 20


def receipt(cut, suffix):
    return json.loads((ROUTES / f"{cut}-{suffix}.json").read_bytes())


def take(stream, length):
    data = stream.read(length)
    if len(data) != length:
        raise ValueError("Truncated archived CPIO member")
    return data


def entry(stream):
    header = take(stream, 110)
    if header[:6] != b"070701":
        raise ValueError("Expected newc archive member")
    fields = [int(header[i:i+8], 16) for i in range(6, 110, 8)]
    raw = take(stream, fields[11])
    if not raw.endswith(b"\0"):
        raise ValueError("CPIO member path did not terminate")
    take(stream, (-stream.tell()) % 4)
    return fields, raw[:-1].decode()


def chunks(stream, length):
    while length:
        data = take(stream, min(length, BLOCK))
        length -= len(data)
        yield data


def old_update():
    source = STORE / "archive" / UPDATE_ARCHIVE
    if sha(source) != UPDATE_ARCHIVE:
        raise ValueError("Retained update vector archive changed")
    with gzip.open(source, "rb") as stream:
        while True:
            fields, name = entry(stream)
            if name == "update-vectors.json":
                return fields, name, take(stream, fields[6])
            if name == "TRAILER!!!":
                raise ValueError("Historical update vector missing")
            stream.seek(fields[6], 1)
            take(stream, (-stream.tell()) % 4)


def raw_schemas(binary, cut):
    rows = {}
    with binary.open("rb") as stream:
        for label, offset in zip(OWNER_ASSETS, EMBEDDED[cut]):
            stream.seek(offset)
            start = stream.read(256 << 10)
            document, end = json.JSONDecoder().raw_decode(start.decode("latin1"))
            if start[end:end + 1] != b"\n" or not isinstance(document, dict):
                raise ValueError("Embedded schema did not have the recorded physical encoding")
            body = start[:end + 1]
            json.loads(body.decode())
            rows[label] = body
            print(json.dumps({"cut": cut, "asset": label, "elfOffset": offset, "bytes": len(body),
                              "sha256": hashlib.sha256(body).hexdigest()}, ensure_ascii=False), flush=True)
    return rows


class Layer:
    def __init__(self, stream):
        self.stream, self.offset = stream, 0

    def write(self, data):
        self.stream.write(data)
        self.offset += len(data)

    def padding(self):
        self.write(bytes((-self.offset) % 4))

    def member(self, fields, name, contents):
        fields = fields.copy()
        fields[0] = self.offset + 1
        self.write(b"070701" + b"".join(f"{n:08x}".encode() for n in fields) + name.encode() + b"\0")
        self.padding()
        start = self.offset
        for data in contents:
            self.write(data)
        if self.offset - start != fields[6]:
            raise ValueError("Reconstructed CPIO member size differs")
        self.padding()

    def asset(self, fields, name, data):
        fields = fields.copy()
        fields[6] = len(data)
        self.member(fields, name, (data,))


def reorder(source, layer, schemas, order, update):
    groups, directories = {}, []
    while True:
        fields, name = entry(source)
        data = take(source, fields[6])
        take(source, (-source.tell()) % 4)
        if name == "scheduler-only":
            break
        if not fields[6]:
            directories.append((fields, name, data))
            continue
        owner = name.split("/")[-3]
        if owner not in OWNER_ASSETS or owner in groups:
            raise ValueError(f"Unknown scheduler archive member: {name}")
        groups[owner] = [*directories, (fields, name, schemas.get(owner, data))]
        directories = []
    if directories or set(groups) != set(OWNER_ASSETS):
        raise ValueError("Archived scheduler records did not form three owning groups")
    if update:
        layer.asset(*update)
    for owner in order:
        for record in groups[owner]:
            layer.asset(*record)
    layer.asset(fields, name, data)


def candidate(path, template, binary, schemas, order, update):
    with path.open("wb") as target, gzip.open(template, "rb") as source:
        with gzip.GzipFile(fileobj=target, mode="wb", filename="", mtime=0, compresslevel=2) as compressed:
            layer = Layer(compressed)
            while True:
                fields, name = entry(source)
                size = fields[6]
                if name == "repo":
                    fields[6] = binary.stat().st_size
                    with binary.open("rb") as image:
                        layer.member(fields, name, chunks(image, fields[6]))
                    source.seek(size, 1)
                else:
                    layer.member(fields, name, chunks(source, size))
                take(source, (-source.tell()) % 4)
                if name == BEGIN_SCHEDULER:
                    reorder(source, layer, schemas, order, update)
                if name == "TRAILER!!!":
                    break
        target.write(bytes((-target.tell()) % 4))


def assembly_digest(components):
    digest = hashlib.sha256()
    for path in components:
        with path.open("rb") as stream:
            for chunk in iter(lambda: stream.read(BLOCK), b""):
                digest.update(chunk)
    return digest.hexdigest()


def recover(cut, baseline, components):
    if cut not in EMBEDDED:
        raise ValueError(f"No historical reconstruction inputs for {cut}")
    checked = receipt(cut, "linux-capsule-verified")
    subject = receipt(cut, "linux-subject")
    binary = Path(subject["binary"])
    if (sha(binary) != checked["binary"] or checked["binary"] != subject["sha256"]
            or binary.stat().st_size != subject["bytes"] or checked["source"] != subject["cut"]):
        raise ValueError("Physical frozen binary and terminal receipt disagree")
    if {k:v for k,v in checked["inputs"].items() if k != "repo"} != {k:v for k,v in baseline["inputs"].items() if k != "repo"}:
        raise ValueError("Recorded common guest inputs changed")
    serial = Path(checked["serial"])
    if serial.name != "serial.log" or serial.parent.parent != STORE or serial.resolve(strict=True) != serial:
        raise ValueError("Physical recorded ticket serial path required")
    if checked["exit"] or checked["virtualizerExit"] or checked["failures"] or sha(serial) != checked["serialSha256"]:
        raise ValueError("Successful independent qualification receipt required")
    base, template, ubuntu = components
    if base.stat().st_size % 4:
        raise ValueError("Expected already aligned archived base")
    update = old_update() if "SEMIO_UPDATE_LINUX_PASS" in checked["markers"] else None
    schemas = raw_schemas(binary, cut)
    dest = serial.with_name("probe-initrd")
    with tempfile.TemporaryDirectory(prefix="reconstruct-", dir=dest.parent) as temp:
        run = Path(temp) / "run.gz"
        for order in permutations(OWNER_ASSETS):
            candidate(run, template, binary, schemas, order, update)
            paths = [base, run, ubuntu]
            digest = assembly_digest(paths)
            print(json.dumps({"cut": cut, "order": order, "update": update is not None, "bytes": sum(p.stat().st_size for p in paths),
                              "sha256": digest, "expected": checked["capsuleSha256"]}, ensure_ascii=False), flush=True)
            if digest != checked["capsuleSha256"]:
                continue
            if not dest.exists():
                with publish(dest, digest) as output:
                    for part in paths:
                        with part.open("rb") as source:
                            shutil.copyfileobj(source, output, BLOCK)
            if sha(dest) != digest:
                raise ValueError("Existing capsule contradicts independent receipt")
            return
    raise ValueError(f"No physical capsule matched the recorded digest for {cut}")


def main():
    baseline = receipt(CONTROL, "linux-capsule-verified")
    _, components = parts(Path(baseline["serial"]).with_name("probe-initrd"))
    for path, size, digest in components:
        if path.stat().st_size != size or sha(path) != digest:
            raise ValueError("Referenced archive component failed its receipt")
    for cut in sys.argv[1:]:
        recover(cut, baseline, [part[0] for part in components])


if __name__ == "__main__":
    main()
