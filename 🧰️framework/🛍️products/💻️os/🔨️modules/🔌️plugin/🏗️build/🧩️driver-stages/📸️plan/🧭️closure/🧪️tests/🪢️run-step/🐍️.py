"""🪢 Independent model of the run snapshot step and the readmission selection (standard library only). usage: python -I this.py fixture.json"""
import json, sys

data = json.load(open(sys.argv[1], encoding="utf8"))


def additions(row):
    environment = row["environment"]
    if environment.get("SEMIO_SOURCE_SNAPSHOT_STEP") and environment.get("SEMIO_SOURCE_SNAPSHOT_OWNER"):
        return {}
    return {"SEMIO_SOURCE_SNAPSHOT_STEP": "playground-run-%d" % row["pid"], "SEMIO_SOURCE_SNAPSHOT_OWNER": str(row["pid"])}


print(json.dumps({"steps": [additions(row) for row in data["steps"]], "describe": [ids + ["--snapshot-sources"] for ids in data["describe"]]}))
