"""Public native landing status against a separately running custody writer and the TS reference."""

import json
import os
from pathlib import Path
import shutil
import statistics
import subprocess
import sys
import tempfile
import time

checkout = Path.cwd()
ticket = Path(__file__).absolute().parent
generated = ticket / "🗑️generated"
native = Path(sys.argv[1]).absolute()
reference = shutil.which("repo")
bun = [reference, "--lang=en", "tools", "exec", "--light", "bun", "--"]
modules = checkout / "🧰️framework/🛍️products/🦑️repo/🔨️modules"
library = modules / "📚️library"
build = library / "🏗️build"
graph = build / "🕸️graph"
generations = graph / "🕰️generations"
land = build / "🚉️land"
contract = land / "🧬️schema/🔣️.json"


def source(path):
    return json.loads(path.read_text(encoding="utf-8"))


def run(argv, environment=None):
    now = time.perf_counter()
    result = subprocess.run(argv, capture_output=True, text=True, env=environment, timeout=15)
    assert result.returncode == 0, (argv, result.stdout, result.stderr)
    return result.stdout, (time.perf_counter() - now) * 1000


def import_from(path, names):
    return f"import {{ {names} }} from {json.dumps(path.as_uri())};\n"


def entry(root, locale, json_mode=False, build_alias=False):
    argv = [str(native), "--repo", str(root), f"--lang={locale}"]
    argv.extend(["build"] if build_alias else [])
    argv.extend(["land", "status"])
    argv.extend(["--json"] if json_mode else [])
    env = {**os.environ, "PATH": str(root), "HOME": str(root)}
    return run(argv, env)


def oracle(root, locale, json_mode=False):
    args = [f"--lang={locale}"] + (["--json"] if json_mode else [])
    program = import_from(land / "⌨️command/🟦️.ts", "runLandCliV1")
    if json_mode:
        program += f'''
import Ajv2020 from 'ajv/dist/2020';
const schema = await Bun.file({json.dumps(str(contract))}).json();
const ajv = new Ajv2020();
const validate = ajv.compile({{$defs:schema.definitions,...schema.definitions.Status}});
'''
    checked = "if (!validate(JSON.parse(line))) throw Error(JSON.stringify(validate.errors));" if json_mode else ""
    program += f'''process.exitCode = await runLandCliV1(
{json.dumps(str(root))}, ["status", ...{json.dumps(args)}], process.env,
(line) => {{ {checked} console.log(line); }});
'''
    return run([*bun, "-e", program])


def fs_state(directory):
    return {str(path.relative_to(directory)): path.read_bytes()
            for path in directory.rglob("*") if path.is_file()}


with tempfile.TemporaryDirectory(prefix="", dir=generated) as directory:
    fixture = Path(directory)
    (fixture / "package.json").write_text('{"workspaces":[]}', encoding="utf-8")
    (fixture / "📋️project.json").write_text("{}", encoding="utf-8")
    registry = modules / "🚀️launcher/🗂️registry/🔣️.json"
    protocol = checkout / source(registry)["language"]["protocol"]
    for path in (registry, protocol):
        destination = fixture / path.relative_to(checkout)
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(path, destination)
    publication = source(build / "🧬️schema/📣️publication.json")["properties"]
    partition = publication["partition"]["const"]
    policy = source(library / "⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json")
    image = source(checkout / "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧬️schema/🔣️.json")
    mount = image["definitions"]["ImageProtocol"]["const"]["mountDirectory"]
    custody = source(generations / "🔐️custody/🧬️schema/🔣️.json")["definitions"]["Policy"]["const"]
    door_parent = fixture / policy["partitions"][partition]["directory"] / mount / "generations"
    door = door_parent / custody["directory"]
    assert json.loads(entry(fixture, "en", True)[0])["reads"] == []
    door.parent.mkdir(parents=True)
    door.write_text("unreadable as directory", encoding="utf-8")
    assert json.loads(entry(fixture, "en", True)[0])["reads"] is None
    assert json.loads(oracle(fixture, "en", True)[0])["reads"] is None
    door.unlink()
    rules = source(land / "🔣️.json")["locks"]
    lock_root = fixture / rules["root"]
    for area in ("z", "a"):
        path = lock_root / f'{rules["directoryPrefix"]}{area}' / rules["ownerFile"]
        if area == "a":
            assert len(str(path).encode("utf-16-le")) // 2 <= 256, path
        path.parent.mkdir(parents=True)
        if area == "a":
            path.write_text("  Alice / Fixture  \n", encoding="utf-8")
    ready = fixture / "ready"
    stop = fixture / "stop"
    program = import_from(generations / "🔐️custody/🟨️.mjs", "createSliceCustodyV1")
    program += import_from(generations / "🪧️door-board/🟨️.mjs", "currentHolderV1")
    program += import_from(generations / "🟨️.mjs", "createNodeFilePortV1")
    program += import_from(generations / "🧩️claims/🟨️.mjs", "createFileClaimLeasePortV1")
    program += f'''
const path = {json.dumps(str(door_parent))};
const custody = createSliceCustodyV1({{root:path,fs:createNodeFilePortV1(),
  lease:createFileClaimLeasePortV1({json.dumps(str(fixture / "leases"))})}});
const holder = currentHolderV1({{argv:["bun","ordinary graph build"]}});
const claim = await custody.hold({{owners:["fixture"],holder}});
try {{
  await claim.progress({{phase:"projects",done:1,total:8}});
  await Bun.write({json.dumps(str(ready))}, JSON.stringify({{holder,token:claim.token}}));
  for (let attempt=0;attempt<400;attempt++) {{
    if (await Bun.file({json.dumps(str(stop))}).exists()) break;
    await Bun.sleep(50);
  }}
}} finally {{ await claim.release(); }}
'''
    child = subprocess.Popen([*bun, "-e", program], stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    try:
        until = time.monotonic() + 10
        while not ready.is_file() and child.poll() is None and time.monotonic() < until:
            time.sleep(.025)
        assert ready.is_file(), child.communicate(timeout=25)
        record = source(ready)
        pid = record["holder"]["pid"]
        stale = source(door / f'{record["token"]}.json')
        stale["holder"]["startedMs"] -= 30_000
        stale["holder"]["command"] = "stale PID reuse"
        stale["ticket"] += 1
        stale["token"] = "f" * 24
        stale_path = door / (stale["token"] + ".json")
        stale_path.write_text(json.dumps(stale), encoding="utf-8")
        before = fs_state(door), fs_state(lock_root)
        result = json.loads(entry(fixture, "en", True)[0])
        expected = json.loads(oracle(fixture, "en", True)[0])
        assert result["locks"] == expected["locks"] == [{"area": "a", "owner": "Alice / Fixture"}, {"area": "z", "owner": "?"}]
        assert result["fixed"] == expected["fixed"]
        assert len(result["reads"]) == len(expected["reads"]) == 1, (result, expected)
        for actual, baseline in zip(result["reads"], expected["reads"], strict=True):
            assert actual.pop("etaMs") is not None and baseline.pop("etaMs") is not None
            assert actual == baseline == {"id": f"pid {pid}", "command": "ordinary graph build"}
        for language in ("en", "de"):
            assert entry(fixture, language)[0] == oracle(fixture, language)[0]
        alias = json.loads(entry(fixture, "en", True, build_alias=True)[0])
        assert [row["id"] for row in alias["reads"]] == [f"pid {pid}"]
        assert before == (fs_state(door), fs_state(lock_root))
    finally:
        stop.touch()
        output, error = child.communicate(timeout=25)
        assert child.returncode == 0, (output, error)
    assert json.loads(entry(fixture, "en", True)[0])["reads"] == []

for command in (str(native), reference):
    results = [run([command, "--lang=en", "land", "status", "--json"])[1] for _ in range(7)]
    print(f"{Path(command).name}: {statistics.median(results):.2f} ms median, {len(results)} samples")
print("Native land status, live custody, PID reuse, locks, locales, JSON Schema and release passed.")
