import base64
import json
import sys
from pathlib import Path

EXPECTED = ("context_resolve", "artifact_create", "artifact_open", "artifact_validate", "artifact_snapshot", "artifact_export", "artifact_export")

def verify(rows):
    calls = [row for row in rows if "call" in row]
    summaries = [row["summary"] for row in rows if "summary" in row]
    assert len(summaries) == 1 and summaries[0]["verdict"] == "PASS"
    assert tuple(row["call"]["name"] for row in calls) == EXPECTED
    assert all(row.get("outcome") == "ok" and not row.get("isError") for row in calls)
    artifact = calls[1]["call"]["arguments"]["artifactId"]
    assert artifact.startswith("e2e-txt-") and "${" not in artifact
    for row in calls[1:]:
        assert row["call"]["arguments"]["artifactId"] == artifact
    outputs = []
    for row, port in zip(calls[-2:], ("artifact:native", "artifact:out")):
        data = row["reply"]
        assert row["call"]["arguments"]["format"] == port
        assert data["artifactId"] == artifact and data["pluginId"] == "stdio-text" and data["format"] == port
        assert data["availablePorts"] == ["artifact:native", "artifact:out"]
        assert "s.stdio.txt@utf-8" in data["declaredExportFormats"]
        raw = base64.b64decode(data["untrusted"]["content"]["contentBase64"], validate=True)
        assert data["contentBytes"] == len(raw)
        outputs.append(raw)
    assert outputs[0] == b"" and outputs[1]
    return {"artifactId": artifact, "nativeBytes": len(outputs[0]), "archiveBytes": len(outputs[1])}

def main():
    rows = [json.loads(line) for line in Path(sys.argv[1]).read_text().splitlines() if line.strip()]
    print(json.dumps(verify(rows)))

if __name__ == "__main__":
    main()
