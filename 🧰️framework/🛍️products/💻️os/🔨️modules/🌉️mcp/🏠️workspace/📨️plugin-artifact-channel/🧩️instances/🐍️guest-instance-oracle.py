"""🐍️ Independent oracle for guest-instance-ids.json: derives the refusals from the mounted-owner JSON schema with no shared code."""
import json, pathlib, sys
here = pathlib.Path(__file__).resolve().parent
schema = json.loads((here.parents[3] / "🔌️plugin/🏇️mounted-owner/🧬️schema/🔣️.json").read_text())
minimum = schema["$defs"]["IdentityV1"]["properties"]["instanceId"]["minimum"]
corpus = json.loads((here / "🧪️tests/🧫️guest-instance-ids.json").read_text())
bad = [row for row in corpus["rows"] if (row["instance"] < minimum) != row["refused"]] + ([] if corpus["minimum"] == minimum else ["minimum"])
print(f"{len(corpus['rows'])} rows, {len(bad)} failed")
sys.exit(1 if bad else 0)
