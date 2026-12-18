"""🪡️ Independent model of graphRealisedPipelineV1: replays the language-neutral corpus with jsonschema (third party) as the admission authority and its own pruning, so the TypeScript implementation is checked against a second implementation."""
import json
import pathlib
import sys

import jsonschema

here = pathlib.Path(__file__).resolve().parent
schema = json.loads(next(here.parents[2].glob("*schema/*.json")).read_text(encoding="utf8"))
corpus = json.loads(next(here.glob("*.json")).read_text(encoding="utf8"))
validator = jsonschema.Draft7Validator({"$ref": "#/definitions/PipelineV1", "definitions": schema["definitions"]})


def realised(pipeline):
    if not validator.is_valid(pipeline) or len({job["id"] for job in pipeline["jobs"]}) != len(pipeline["jobs"]):
        return None
    passes = pipeline.get("passes", [])
    components = [name for row in passes for name in row["components"]]
    if len({row["task"] for row in passes}) != len(passes) or len({row["workspace"] for row in passes}) != len(passes) or len(set(components)) != len(components):
        return None
    gone = {"job:" + job["id"] for job in pipeline["jobs"] if "task" in job}
    if not gone and "passes" not in pipeline:
        return pipeline
    out = {key: value for key, value in pipeline.items() if key not in ("jobs", "stageAfter", "passes")}
    out["jobs"] = [dict(job, after=[name for name in job["after"] if name not in gone]) for job in pipeline["jobs"] if "task" not in job]
    stages = {stage: [name for name in names if name not in gone] for stage, names in pipeline.get("stageAfter", {}).items()}
    stages = {stage: names for stage, names in stages.items() if names}
    if stages:
        out["stageAfter"] = stages
    return out


failures = [row["name"] for row in corpus["cases"] if realised(row["pipeline"]) != (row["expected"] if not row["refused"] else None)]
print(f"graph-realised model: {len(corpus['cases']) - len(failures)} of {len(corpus['cases'])} agree")
sys.exit(1 if failures else 0)
