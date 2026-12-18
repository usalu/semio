"""🎞️ Independent model of the play release graph corpus: reads the project declarations and the corpus with the standard library, validates the pipeline with jsonschema (third party), and computes the `dist` file list from the corpus alone (page families, the files every page carries), so the TypeScript orchestration is checked against a second implementation."""
import json
import pathlib
import re
import sys

import jsonschema

here = pathlib.Path(__file__).resolve().parent
repository = here.parents[3]
corpus = json.loads(next(here.glob("*.json")).read_text(encoding="utf8"))


def project_file(directory):
    return next(path for path in sorted(directory.iterdir()) if path.name.endswith("project.json"))


def owner(root):
    directory = repository / root
    while not any(path.name.endswith("project.json") for path in directory.iterdir()):
        directory = directory.parent
    return project_file(directory)


def words(command):
    return [match[0] or match[1] for match in re.findall(r'"([^"]*)"|(\S+)', command)]


def script(tokens, cwd):
    return [str((cwd / tokens[1]).resolve()), *tokens[2:]]


play_file = project_file(here.parents[1])
play = json.loads(play_file.read_text(encoding="utf8"))
pipeline = play["targets"][corpus["build"]["target"]]["metadata"]["semio"]["release"]
schema_file = next((repository / "🧰️framework").glob("*modules/*process/*artifacts/*native-build/*component-pass/*schema/*.json"))
schema = json.loads(schema_file.read_text(encoding="utf8"))
errors = []
check = lambda ok, text: ok or errors.append(text)

validator = jsonschema.Draft7Validator({"$ref": "#/definitions/PipelineV1", "definitions": schema["definitions"]})
check(validator.is_valid(pipeline), "pipeline violates the closed schema")
check([job["id"] for job in pipeline["jobs"]] == [row["id"] for row in corpus["jobs"]], "job ids")
check(pipeline["prerequisites"] == corpus["build"]["prerequisites"], "prerequisites")
tasks = [row["task"] for row in corpus["jobs"]]
build = play["targets"][corpus["build"]["target"]]
check(build["cache"] is corpus["build"]["cache"], "build cache flag")
pass_tasks = [row["task"] for row in corpus["passes"]["rows"]]
check(sorted(build["dependsOn"]) == sorted(tasks + pass_tasks + corpus["build"]["prerequisites"]), "build dependsOn")
check(set(tasks + pass_tasks + corpus["build"]["prerequisites"]) <= set(play["targets"][corpus["acceptReleaseNorms"]]["dependsOn"]), "accept-release-norms dependsOn")

edges = {}
for row in corpus["jobs"]:
    job = next(job for job in pipeline["jobs"] if job["id"] == row["id"])
    file = owner(job["root"])
    project = json.loads(file.read_text(encoding="utf8"))
    name, target = job["task"].rsplit(":", 1)
    declaration = project["targets"][target]
    check(job["task"] == row["task"] and project["name"] == name, row["id"] + " task owner")
    check((declaration.get("cache") is True) == row["cache"], row["id"] + " cache")
    check(declaration.get("outputs", []) == row["outputs"] and declaration.get("outputs"), row["id"] + " outputs")
    refs = [ref if ":" in ref else name + ":" + ref for ref in declaration.get("dependsOn", [])]
    check(refs == row["requires"], row["id"] + " requires")
    edges[row["task"]] = refs
    cwd = declaration.get("options", {}).get("cwd")
    base = file.parent if cwd in (None, "{projectRoot}") else repository / cwd
    check(script(words(declaration["options"]["command"]), base) == script(job["command"], repository / job["root"]), row["id"] + " command")


def reach(start):
    seen, todo = set(), [start]
    while todo:
        for nxt in edges.get(todo.pop(), []):
            if nxt not in seen:
                seen.add(nxt)
                todo.append(nxt)
    return seen


for job in pipeline["jobs"]:
    for after in job["after"]:
        before = next(other for other in pipeline["jobs"] if "job:" + other["id"] == after)
        dropped = any(row["job"] == job["id"] and row["after"] == after for row in corpus["droppedOrdering"])
        check((before["task"] in reach(job["task"])) is (not dropped), job["id"] + " after " + after)

passes = corpus["passes"]
check([{"workspace": row["workspace"], "components": row["components"], "task": row["task"]} for row in passes["rows"]] == pipeline.get("passes"), "declared passes")
check(len(passes["rows"]) == 28 and len({row["task"] for row in passes["rows"]}) == 28, "28 distinct pass tasks")
every = [component for row in passes["rows"] for component in row["components"]]
check(len(every) == len(set(every)) == passes["components"], "every component is in exactly one pass")
policy = json.loads((repository / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json").read_text(encoding="utf8"))["toolchains"]["cargo"]
named = play["namedInputs"]["componentPassSources"]
check("sharedGlobals" in named and all({"env": name} in named for name in policy["environment"] + [passes["generation"]]) and all({"runtime": command} in named for command in policy["commands"]), "pass named input covers the Cargo toolchain")
stage_jobs = sorted({next(job["task"] for job in pipeline["jobs"] if "job:" + job["id"] == name) for names in pipeline.get("stageAfter", {}).values() for name in names})
check(sorted(passes["stageJobs"]) == stage_jobs, "stage jobs")
driver_script = (repository / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📜️script.ts").resolve()
crates = {}
for root in ("🌎️hub", "✏️s"):
    for manifest in (repository / root).rglob("Cargo.toml"):
        if any(part in ("node_modules", "target", ".cache", "dist") for part in manifest.parts):
            continue
        text = manifest.read_text(encoding="utf8")
        found = re.search(r'^\[package\.metadata\.component\]\s*\npackage\s*=\s*"semio:([^"]+)"', text, re.M)
        link = re.search(r'^\[package\][^\[]*?^workspace\s*=\s*"([^"]+)"', text, re.M | re.S)
        if found and link:
            crates[found.group(1)] = (manifest.parent / link.group(1)).resolve() / "Cargo.toml"
for row in passes["rows"]:
    target = play["targets"][row["target"]]
    tokens = words(target["options"]["command"])
    check(tokens[0] == "repo" and tokens[2] == "pass" and (repository / tokens[1]).resolve() == driver_script, row["target"] + " command")
    arguments = tokens[3:]
    check(arguments[:2] == ["--workspace", row["workspace"]] and arguments[2::2] == ["--component"] * len(row["components"]) and arguments[3::2] == row["components"], row["target"] + " arguments")
    check(target.get("cache") is True and target["outputs"] == row["outputs"] and target["dependsOn"] == passes["stageJobs"] + passes["prerequisites"] + passes["tools"], row["target"] + " cache outputs dependsOn")
    check(target["inputs"] == ["componentPassSources", {"dependentTasksOutputFiles": "**/*"}] and target["metadata"]["semio"]["componentPassV1"] == {"version": 1, "workspace": row["workspace"]}, row["target"] + " inputs marker")
    check(set(passes["stageJobs"]) | set(passes["prerequisites"]) <= set(target["dependsOn"]), row["target"] + " stage and prerequisite order")
    for component in row["components"]:
        check(crates.get(component) == (repository / row["workspace"]).resolve(), row["target"] + " component " + component + " belongs to the workspace")

dist = corpus["dist"]
families = {directory: family for family, directories in dist["families"].items() for directory in directories}
site = {file for files in dist["contributions"].values() for file in files} | {file for files in dist["passContributions"].values() for file in files}
pages = {}
for file in site:
    top = file.split("/")[0]
    pages.setdefault(families.get(top, "play") if "/" in file else "play", set()).add(file)
listing = []
for page, files in pages.items():
    listing += [(page, ".nojekyll"), (page, "CNAME"), (page, "_headers")] + [(page, *file.split("/")) for file in files]
modelled = ["/".join(parts) for parts in sorted(set(listing))]
if "--write" in sys.argv:
    dist["expected"] = modelled
    next(here.glob("*.json")).write_text(json.dumps(corpus, ensure_ascii=False, indent=2) + "\n", encoding="utf8")
check(modelled == dist["expected"], "dist file list")
print("play release graph model: " + ("agrees" if not errors else "disagrees: " + "; ".join(errors)))
sys.exit(1 if errors else 0)
