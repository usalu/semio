"""🗝️ Independent oracle of the shared store verdict cases."""
import json
import re
from pathlib import Path

FIXTURE = json.loads((Path(__file__).parent / "🔣️.json").read_text(encoding="utf-8"))
ACCESS = {"ok", "missing", "denied", "waiting-for-consent", "stalled"}


def file_name(store):
    return re.sub(r"[^A-Za-z0-9]+", "_", store)[-120:] + ".json"


def adoptable(access, age):
    return access != "ok" and access in ACCESS and 0 <= age < FIXTURE["sharedVerdictMilliseconds"]


for row in FIXTURE["fileNames"]:
    assert file_name(row["store"]) == row["file"], row
for row in FIXTURE["adoption"]:
    assert adoptable(row["access"], row["ageMilliseconds"]) == row["adopted"], row
print("shared verdict: ok")
