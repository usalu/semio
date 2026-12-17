import json
import sys
from pathlib import Path

rows = [json.loads(line) for line in Path(sys.argv[1]).read_text().splitlines() if line.strip()]
assert rows[-1]["summary"]["verdict"] == "PASS", rows[-1]
calls = [row for row in rows if "call" in row]
assert [row["call"]["name"] for row in calls] == [
    "context_resolve", "artifact_create", "inference_submit", "inference_events",
    "inference_get", "inference_get", "inference_run", "inference_get",
]
for row in calls:
    assert row["outcome"] == row["expect"], row
_, created, submission, events, foreign, async_read, sync_call, sync_read = calls
submitted = submission["reply"]
page = events["reply"]["job"]
result = async_read["reply"]
artifact = created["call"]["arguments"]["artifactId"]
assert foreign["outcome"] == "NOT_FOUND"
assert foreign["call"]["arguments"] == dict(async_read["call"]["arguments"], pluginId="wfc")
assert "payload" not in foreign["reply"]
assert submitted["jobHandle"] and page["jobId"] == submitted["job"]["jobId"]
assert (page["schema"], page["site"], page["state"], page["proposalState"]) == ("semio.mcp.inference-job/v1", "guest", "succeeded", "none")
assert (page["pluginId"], page["artifactKind"], page["serviceId"], page["documentId"]) == ("gis", "s.gis.gismap", "s.gis.gismap.inference", artifact)
assert not page["cancelRequested"]
payload = page["result"]
assert isinstance(payload, dict) and set(payload) == {"positionCount", "routeCount", "regionCount", "bounds"}
for key in ("positionCount", "routeCount", "regionCount"):
    assert type(payload[key]) is int and payload[key] >= 0
bounds = payload["bounds"]
if bounds is not None:
    assert set(bounds) == {"lonMin", "lonMax", "latMin", "latMax"}
    assert bounds["lonMin"] <= bounds["lonMax"] and bounds["latMin"] <= bounds["latMax"]
assert result["jobId"] == page["jobId"] and result["artifactId"] == artifact and result["payload"] == payload
observed = [event["ordinal"] for event in page["events"]] + [progress["cursor"] for progress in page["progress"]]
assert observed and len(observed) == len(set(observed)) and all(0 < ordinal <= page["nextCursor"] for ordinal in observed)
assert [event["ordinal"] for event in page["events"]] == sorted(event["ordinal"] for event in page["events"])
assert [progress["cursor"] for progress in page["progress"]] == sorted(progress["cursor"] for progress in page["progress"])
run = sync_call["reply"]
assert (run["artifactId"], run["artifactKind"], run["inferenceSchema"], run["pluginId"], run["site"]) == (
    artifact, "s.gis.gismap", "s.gis.gismap.inference", "gis", "guest",
)
assert run["status"] == "SUCCEEDED" and run["complete"] is True and run["payloadBytes"] > 0
assert run["jobId"] and run["jobId"] != page["jobId"]
assert run["cancellationId"] == sync_call["call"]["arguments"]["cancellationId"]
assert run["payload"] == payload and sync_read["reply"] == run
print("GIS guest submit, events, synchronous run and both exact retained results verified")
