"""🧮️ Independent model of graphRealisedWorkV1: replays the language-neutral corpus with jsonschema (third party) as the admission authority and its own set arithmetic."""
import json
import pathlib
import sys

import jsonschema

here = pathlib.Path(__file__).resolve().parent
schema = json.loads(next(here.parents[2].glob("*schema/*.json")).read_text(encoding="utf8"))
corpus = json.loads(next(here.glob("*.json")).read_text(encoding="utf8"))
validator = jsonschema.Draft7Validator({"$ref": "#/definitions/PipelineV1", "definitions": schema["definitions"]})


def work(pipeline, components):
    if not validator.is_valid(pipeline):
        return None
    passes = pipeline.get("passes", [])
    open_jobs = [job for job in pipeline["jobs"] if "task" not in job]
    if not passes:
        return {"components": None if components is None else sorted(components), "openJobs": len(open_jobs), "idle": False}
    if components is None:
        return None
    taken = {name for row in passes for name in row["components"]}
    if not taken <= set(components):
        return None
    rest = sorted(set(components) - taken)
    return {"components": rest, "openJobs": len(open_jobs), "idle": not rest and not open_jobs}


failures = [row["name"] for row in corpus["cases"] if work(row["pipeline"], row["components"]) != row["expected"]]
print(f"graph-realised work model: {len(corpus['cases']) - len(failures)} of {len(corpus['cases'])} agree")
sys.exit(1 if failures else 0)
