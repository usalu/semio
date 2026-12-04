"""Measure and validate a public native profile and its Unix interpreter handoff."""

import json
import os
from pathlib import Path
import statistics
import subprocess
import sys
import tempfile
import time

binary = Path(sys.argv[1]).absolute()
ticket = Path(__file__).absolute().parent
generated = ticket / "🗑️generated"
repo = Path.cwd()
profile = repo / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⏱️profile"
schema = profile / "🧬️schema/🔣️.json"


def invoke(arguments, mode="off", status=0):
    env = {**os.environ, "SEMIO_REPO_PROFILE":mode, "SEMIO_LANGUAGE":"en",
           "SEMIO_REPO_BINARY":str(binary)}
    started = time.monotonic()
    process = subprocess.run([binary, *arguments], capture_output=True, text=True, env=env, timeout=100)
    assert process.returncode == status, (arguments, process.returncode, process.stderr)
    return process, (time.monotonic()-started)*1000


def documents(stderr):
    return [json.loads(line) for line in stderr.splitlines() if line.startswith("{") and line.endswith("}")]


validators = []
for args, owner in [(["--help"],"help"), (["--version"],"version")]:
    measurements = {"off": [], "json": []}
    for _ in range(12):
        plain, wall = invoke(args)
        assert not documents(plain.stderr)
        measurements["off"].append(wall)
        rendered, wall = invoke(args,"json")
        assert rendered.stdout == plain.stdout
        (process,) = documents(rendered.stderr)
        assert any(row["phase"]=="cli.fast.served" and row.get("detail")==owner for row in process["rows"])
        validators.append(process)
        measurements["json"].append(wall)
    print(owner, {name:round(statistics.median(samples), 3) for name,samples in measurements.items()},flush=True)

land = documents(invoke(["land","status","--json"],"json")[0].stderr)
assert len(land)==1 and any(row["phase"]=="cli.native.served" and row.get("detail")=="land" for row in land[0]["rows"])
validators.extend(land)
table = invoke(["--help"],"table")[0].stderr.splitlines()
assert table[0].startswith("#repo-profile\tversion=1\tpid=")
assert table[1] == "#seq\tdepth\tphase\tstart\tduration\tself\tdetail"
assert table[-1].startswith("#total\t")
invalid = invoke(["--help"],"invalid",status=2)[0]
assert invalid.stdout == "" and "Erwartet SEMIO_REPO_PROFILE" in invalid.stderr

with tempfile.TemporaryDirectory(prefix="prof", dir=generated) as directory:
    fixture = Path(directory)
    source = fixture / "fixture.mjs"
    uri = (profile / "🟨️.mjs").as_uri()
    source.write_text(f'import {{profilePhaseV1}} from {json.dumps(uri)};\n'
                      'await profilePhaseV1("tool.fixture",async()=>{await Bun.sleep(20);console.log("profile exec complete");});\n',
                      encoding="utf-8")
    execution = invoke([source],"json")[0]
    assert execution.stdout=="profile exec complete\n"
    owned = documents(execution.stderr)
    assert len(owned)==2, execution.stderr
    assert owned[0]["timeOrigin"]<owned[1]["timeOrigin"]
    assert (owned[0]["pid"]==owned[1]["pid"]) == (os.name=="posix")
    assert any(row["phase"]=="door.runtime" for row in owned[0]["rows"])
    assert any(row["phase"]=="tool.fixture" and row["duration"]>=20 for row in owned[1]["rows"])
    validators.extend(owned)
    owner = fixture / "owner.mjs"
    owner.write_text(f'import {{profilePhaseV1}} from {json.dumps(uri)};\n'
                     'await profilePhaseV1("tool.owner",async()=>{'
                     f'const child=Bun.spawn([{json.dumps(str(binary))},{json.dumps(str(source))}],'
                     '{stdout:"inherit",stderr:"inherit"});'
                     'if(await child.exited!==0)throw Error("child failed");});\n',encoding="utf-8")
    nested, elapsed = invoke([owner],"json")
    assert nested.stdout=="profile exec complete\n"
    related = documents(nested.stderr)
    assert len(related)==4 and len({doc["pid"] for doc in related})==(2 if os.name=="posix" else 4)
    validators.extend(related)
    packet = fixture / "profiles.json"
    packet.write_text(json.dumps({"documents":validators,"related":related,"wall":elapsed}),encoding="utf-8")
    timeline = (profile / "📐️timeline/🟦️.ts").as_uri()
    program = f'''
import Ajv from "ajv";
const schema = await Bun.file({json.dumps(str(schema))}).json();
const {{projectPhaseTimeV1}} = await import({json.dumps(timeline)});
const {{documents,related,wall}} = await Bun.file({json.dumps(str(packet))}).json();
const project = projectPhaseTimeV1([...related,related[0]],wall,phase=>phase.startsWith("rt."));
const exclusive = [...project.phases.values()].reduce((left,right)=>left+right,0);
const previous = related.flatMap(doc=>doc.rows).reduce((sum,row)=>sum+row.self,0);
if (!(exclusive<previous && Math.abs(exclusive+project.uncovered-wall)<0.001 &&
    project.processes===new Set(related.map(doc=>doc.pid)).size &&
    project.phases.has("tool.owner")&&project.phases.has("tool.fixture"))) throw new Error("Overlapping action was not charged exactly once");
const validate = new Ajv({{strict:false}}).compile({{definitions:schema.definitions,$ref:"#/definitions/Profile"}});
for (const doc of documents) if (!validate(doc)) throw new Error(JSON.stringify(validate.errors));
console.log(documents.length);
'''
    validated = subprocess.run(["repo","--lang=en","tools","exec","--light","bun","--","-e",program],
                               text=True,capture_output=True,timeout=60,check=True)
    assert validated.stdout.strip()==str(len(validators)), validated
    print("Ajv validated", len(validators), "native and script profiles", flush=True)

manifest = invoke(["bench","latency","--commands=help,version,build-routes,missing-target","--runs=3","--strict","--json"])[0]
report = json.loads(manifest.stdout)
for command in report["results"]:
    assert command["status"]=="ran" and command["verdict"]["status"]=="ok", command
    spans = [sample["observation"] for sample in command["samples"]]
    assert all(sample["processes"]>=1 and abs(sum(sample["phases"].values())-sample["wallMs"])<0.7 for sample in spans)
    print("benchmark",command["command"],"median milliseconds", statistics.median(sample["wallMs"] for sample in spans),
          "processes",[sample["processes"] for sample in spans],flush=True)
