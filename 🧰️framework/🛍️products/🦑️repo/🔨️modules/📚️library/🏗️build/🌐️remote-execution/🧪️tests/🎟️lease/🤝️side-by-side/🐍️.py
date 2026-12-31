"""🤝️ Independent model: how many units a lent build runs at once, counted up one by one while memory, cores and the bound allow the next."""
import json
from pathlib import Path

here = Path(__file__).parent
rules = json.loads((here / "../../../🛰️agent/🎟️lease/🤝️side-by-side/🧬️schema/🔣️.json").resolve().read_text(encoding="utf-8"))["policy"]
found = {}
for case in json.loads((here / "🔣️.json").read_text(encoding="utf-8"))["cases"]:
    jobs, here = 1, rules["attended"]
    foreign = {here["residentOperation"]}
    busy = [row for row in case["own"] if row[1] != "lent" and row[0] not in foreign and row[2] < here["standingMilliseconds"]] + [row for row in case["waits"] if row[1] != "lent" and row[0] not in foreign]
    bound = here["maximumJobs"] if busy or case["idle"] is None or case["idle"] < here["idleMilliseconds"] else rules["maximumJobs"]
    while case["needClass"] in rules["needClasses"] and jobs < bound and (jobs + 1) * rules["megabytesPerJob"] <= case["megabytes"] and jobs + 1 + rules["coresKept"] <= case["cores"]:
        jobs += 1
    found[case["id"]] = jobs
print(json.dumps(found))
