"""🧩️ Writes the 28 component pass targets, their `passes` declaration, the `build` and `accept-release-norms` dependencies and the pass section of the release graph corpus from `🗑️generated/play-component-passes-plan.json` (made by `play-component-passes-plan.ts` from the real planner). Idempotent: every pass target is replaced, nothing else is touched."""
import json
import pathlib
import re

ticket = pathlib.Path(__file__).resolve().parent
repo = ticket.parents[6]
play = repo / "🏢️semio-tech/🎡️play"
project_file = next(play.glob("*project.json"))
corpus_file = play / "🧪️tests/🕸️release-job-graph/🔣️.json"
plan = json.loads((ticket / "🗑️generated/play-component-passes-plan.json").read_text(encoding="utf8"))
policy = json.loads((repo / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json").read_text(encoding="utf8"))["toolchains"]["cargo"]

PROJECT = "@semio-tech/semio-tech-play"
SCRIPT = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📜️script.ts"
BINARYEN = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🕸️wasm/🧬️schema/🔣️.json"
STAGE_JOBS = ["@semio-tech/os-plugin-describe-rs:release-tool", "@semio-tech/os-plugin-native-transpile-rs:release-tool", "semio-framework-canvas-font-assets:build", "semio-os-infinite:fonts", "@semio-tech/framework-plugin-web:support"]
TOOLS = ["workspace:deps-wasm-opt"]
GENERATION = "SEMIO_NATIVE_BUILD_GENERATION"


def slug(row):
    if len(row["components"]) == 1:
        return row["components"][0]
    return re.sub(r"[^a-z0-9]+", "-", pathlib.PurePosixPath(row["workspace"]).parent.name.lower().encode("ascii", "ignore").decode()).strip("-")


def named_inputs():
    return [
        "sharedGlobals",
        "cargoToolchain",
        *["{workspaceRoot}/" + name for name in ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml", ".cargo/config.toml", BINARYEN]],
        *["{workspaceRoot}/" + root + "/**/*" for root in ["🧰️framework", "✏️s", "🌎️hub"]],
        *["!{workspaceRoot}/**/" + name + "/**/*" for name in ["🧪️tests", "node_modules", "dist", ".🧾️store", "target", ".cache", ".🧬semio"]],
        *[{"env": name} for name in [*policy["environment"], GENERATION]],
        *[{"runtime": command} for command in policy["commands"]],
        {"externalDependencies": ["@bytecodealliance/jco", "@bytecodealliance/preview2-shim"]},
    ]


def target(row, prerequisites):
    name = "component-pass-" + slug(row)
    command = f'repo {json.dumps(SCRIPT, ensure_ascii=False)} pass --workspace {json.dumps(row["workspace"], ensure_ascii=False)} ' + " ".join(f"--component {component}" for component in row["components"])
    return name, {
        "executor": "repo:script",
        "cache": True,
        "inputs": ["componentPassSources", {"dependentTasksOutputFiles": "**/*"}],
        "outputs": ["{projectRoot}/.🧾️store/" + name + ".json"],
        "dependsOn": [*STAGE_JOBS, *prerequisites, *TOOLS],
        "options": {"cwd": ".", "command": command, "forwardAllArgs": False},
        "metadata": {"semio": {"cache": {"version": 1, "class": "deterministic", "reason": "pure-function-of-inputs"}, "componentPassV1": {"version": 1, "workspace": row["workspace"]}}},
    }


project = json.loads(project_file.read_text(encoding="utf8"))
build = project["targets"]["build"]
release = build["metadata"]["semio"]["release"]
old = [name for name in project["targets"] if name.startswith("component-pass-")]
for name in old:
    del project["targets"][name]
targets, passes = {}, []
for row in plan["passes"]:
    name, body = target(row, release["prerequisites"])
    assert name not in targets, name
    targets[name] = body
    passes.append({"workspace": row["workspace"], "components": row["components"], "task": f"{PROJECT}:{name}"})
position = list(project["targets"]).index("bundle") + 1
items = list(project["targets"].items())
project["targets"] = dict(items[:position] + list(targets.items()) + items[position:])
project["namedInputs"]["componentPassSources"] = named_inputs()
release["passes"] = passes
tasks = [row["task"] for row in passes]
for key in ("build", "accept-release-norms"):
    kept = [value for value in project["targets"][key]["dependsOn"] if not value.startswith(PROJECT + ":component-pass-")]
    project["targets"][key]["dependsOn"] = sorted(set(kept + tasks))
project_file.write_text(json.dumps(project, indent=2, ensure_ascii=False) + "\n", encoding="utf8")

corpus = json.loads(corpus_file.read_text(encoding="utf8"))
corpus["passes"] = {
    "stageJobs": STAGE_JOBS,
    "prerequisites": release["prerequisites"],
    "tools": TOOLS,
    "generation": GENERATION,
    "components": plan["components"],
    "rows": [{"target": row["task"].split(":")[1], "workspace": row["workspace"], "components": row["components"], "task": row["task"], "cache": True, "outputs": ["{projectRoot}/.🧾️store/" + row["task"].split(":")[1] + ".json"]} for row in passes],
}
corpus_file.write_text(json.dumps(corpus, indent=2, ensure_ascii=False) + "\n", encoding="utf8")
print(f"{len(targets)} pass targets, {len(old)} replaced")
