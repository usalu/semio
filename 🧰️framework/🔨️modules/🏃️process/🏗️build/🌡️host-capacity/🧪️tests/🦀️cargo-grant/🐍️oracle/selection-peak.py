"""Oracle of the Cargo selection peak: the closure hint, never above the measured peak of the exact selection class."""
import json,sys

def selection_peak(hint,measured):
    return hint if hint is None or measured is None else min(hint,measured)

for row in json.load(open(sys.argv[1]))["cases"]:
    assert selection_peak(row.get("hint"),row.get("measured"))==row.get("expected"),row["name"]
print("ok")
