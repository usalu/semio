"""🧪 Exercises successor waiter identity rules without launching a release."""

import hashlib
import json
from pathlib import Path
import runpy
import subprocess
from tempfile import TemporaryDirectory


ticket = Path(__file__).resolve().parent
fixture = ticket / "installer-qualification-waiter-vectors.json"
waiter = runpy.run_path(str(ticket / "installer-qualification-waiter.py"))
oracle = r"""
const rows = JSON.parse(require("node:fs").readFileSync(process.argv[1]));
const Ajv = require("ajv");
const invalid = ["sameRun", "wrongRun", "wrongCustodyProducer", "wrongCustodySource",
    "wrongEvidenceProducer", "wrongEvidenceDigest", "wrongReleaseSource", "duplicate"];
const valid = new Ajv().compile({
    type: "object",
    additionalProperties: false,
    required: ["id", "accepted"],
    properties: {
        id: {type: "string"}, accepted: {type: "boolean"},
        producerState: {const: "finished"}, producerExit: {const: 0},
        witnessState: {const: "finished"}, witnessExit: {const: 0},
        ...Object.fromEntries(invalid.map(key => [key, {const: false}]))
    }
});
console.log(JSON.stringify(rows.map(row => valid(row))));
"""
cases = json.loads(fixture.read_bytes())
expected = json.loads(subprocess.check_output(["node", "-e", oracle, str(fixture)], text=True))
assert expected == [row["accepted"] for row in cases]
producer_id, witness_id = "20261217T000000000Z-10-aaaaaa", "20261217T000000001Z-11-bbbbbb"
source, swapped = "1" * 64, "2" * 64


def write(path, value):
    raw = json.dumps(value, separators=(",", ":")).encode() + b"\n"
    path.write_bytes(raw)
    return hashlib.sha256(raw).hexdigest()


with TemporaryDirectory(prefix="waiter-fixture-", dir=ticket / "🗑️generated") as temporary:
    for row in cases:
        root = Path(temporary).resolve() / row["id"]
        generated = root / "🗑️generated"
        archive = generated / "ia-fixture"
        files = archive / "files"
        producer, witness = root / producer_id, root / witness_id
        for folder in (files, producer, witness):
            folder.mkdir(parents=True)
        write(producer / "run.json", {"id": witness_id if row.get("wrongRun") else producer_id,
              "state": row.get("producerState", "finished"), "exitCode": row.get("producerExit", 0)})
        write(witness / "run.json", {"id": witness_id, "state": row.get("witnessState", "finished"),
              "exitCode": row.get("witnessExit", 0)})
        digest = write(archive / "evidence.json", {"version": 1,
                      "producer": witness_id if row.get("wrongEvidenceProducer") else producer_id,
                      "sourceDigest": source})
        release = generated / "release.json"
        release_digest = write(release, {"source": swapped if row.get("wrongReleaseSource") else source})
        write(producer / "output.log", {"kind": "semio-private-frozen-release",
              "receipt": {"path": str(release), "sha256": release_digest}})
        log = witness / "output.log"
        write(log, {"kind": "private-install-archive-custody",
              "producer": witness_id if row.get("wrongCustodyProducer") else producer_id,
              "source": swapped if row.get("wrongCustodySource") else source, "root": str(archive),
              "sha256": swapped if row.get("wrongEvidenceDigest") else digest})
        if row.get("duplicate"):
            raw = log.read_bytes()
            log.write_bytes(raw + raw)
        try:
            waiter["identity"](producer_id, producer_id if row.get("sameRun") else witness_id, source)
            assert waiter["ready"](producer, producer_id, lambda _: False)
            assert waiter["ready"](witness, witness_id, lambda _: False)
            result = waiter["authenticate"](generated, producer, witness, source)
        except ValueError:
            assert not row["accepted"], row["id"]
        else:
            assert row["accepted"] and result == (files, digest, release_digest), row["id"]
print(f"{len(cases)} portable successor custody cases agree with Ajv")
