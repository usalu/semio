import json, os, subprocess, sys
from pathlib import Path

here = Path(__file__).resolve().parent
out = here / "🗑️generated"
catalog = Path("✏️s/🧑‍💻dev/🧩️catalog/🤖️generated").resolve()
plugins = {p["pluginId"]: p["cratePath"] for p in json.loads((catalog / "🦀️catalog.json").read_text())["plugins"]}
models = []
for head in Path(".cache/b/p/m/browser/prototype/component-models").resolve().glob("*/head.json"):
    root = head.parent / json.loads(head.read_text())["generation"]
    plugin = json.loads((root / "🧾️receipt.json").read_text())["pluginId"]
    model = dict(pluginId=plugin, cratePath=plugins[plugin], root=str(root))
    actor = root / "🌱️actor.json"
    if actor.exists():
        data = json.loads(actor.read_text())
        model["preparedActor"] = {k:data[k] for k in ("imageBytes","imageSha256")}
    models.append(model)
env = out / "session-env.json"
env.write_text(json.dumps(dict(SEMIO_PLUGIN_CATALOG=str(catalog), SEMIO_MCP_COMPONENT_MODELS=json.dumps(dict(version=1, mode="prototype", models=models),ensure_ascii=False))))
binary = next(Path(".cache/b/r/m/published").resolve().glob("*/prototype/semio-os-mcp"))
for flow in sys.argv[1:]:
    with (out / f"session-{flow}.jsonl").open("w") as log:
        result = subprocess.run([sys.executable, here / "🐍️probe-flow.py", here / f"🧪️flow-{flow}.jsonl", "420"], stdout=log, env=dict(os.environ,NATIVE_BINARY=str(binary),NATIVE_ENV=str(env),PROBE_STDERR=str(out / f"session-{flow}.err")))
    print(flow,result.returncode,(Path(log.name).read_text().splitlines() or ["empty"])[-1][:500],flush=True)
