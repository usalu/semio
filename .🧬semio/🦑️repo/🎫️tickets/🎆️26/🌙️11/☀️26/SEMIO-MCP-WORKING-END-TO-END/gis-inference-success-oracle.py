import json
import sqlite3
from pathlib import Path
root = Path(__file__).resolve().parents[7]
flow = [json.loads(line) for line in Path(__file__).with_name("gis-inference-success.jsonl").read_text().splitlines() if line.strip()]
descriptor = json.loads((root / "🌎️hub/🧩️compositions/🌍️gis/🧩️component/🔣️.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table services(body text)")
db.executemany("insert into services values (?)", [(json.dumps(x),) for x in descriptor["contributions"]["inferenceServices"]])
created = next(row for row in flow if row["name"] == "artifact_create")["arguments"]
submitted, run = [row["arguments"] for row in flow if row["name"] in ("inference_submit", "inference_run")]
for request, id_key in ((submitted, "documentId"), (run, "artifactId")):
    result = db.execute("select json_extract(body,'$.owner'), json_extract(body,'$.artifactKind'), json_extract(body,'$.payload.artifactBinding.encoding') from services where json_extract(body,'$.inferenceSchema')=?", (request["inferenceSchema"],)).fetchone()
    assert result == (request["pluginId"], created["kind"], "artifact-pack-bytes")
    assert request[id_key] == created["artifactId"] and "payload" not in request
assert submitted["cancellationId"] != run["cancellationId"]
print("SQLite verified both GIS inference surfaces use the declared service and exact artifact pack")
