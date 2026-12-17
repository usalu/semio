import hashlib, json, os, shutil, subprocess, sys, tempfile
from pathlib import Path

def digest(stream):
    result = hashlib.sha256()
    for chunk in iter(lambda: stream.read(1024 * 1024), b""):
        result.update(chunk)
    return result

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
catalog = Path("✏️s/🧑‍💻dev/🧩️catalog/🤖️generated").resolve()
test_model_env = os.environ.get("NATIVE_MODEL_ENV")
if test_model_env:
    manifest = json.loads(json.loads(Path(test_model_env).read_text())["SEMIO_MCP_COMPONENT_MODELS"])
else:
    manifest = json.loads((generated / "wasm-models.json").read_text())
binary = os.environ.get("NATIVE_BINARY", str(generated / "target/debug/semio-os-mcp"))
plugins = {p["pluginId"]: p["cratePath"] for p in json.loads((catalog / "🦀️catalog.json").read_text())["plugins"]}
for model in manifest["models"]:
    assert model["cratePath"] == plugins[model["pluginId"]]
    root = Path(model["root"])
    assert (root / "📦️component.wasm").is_file()
    assert json.loads((root / "🔣️.json").read_text())["manifest"]["pluginId"] == model["pluginId"]
    prepared = generated / "described" / model["pluginId"] / "📦️actor.semio"
    if prepared.exists() and os.environ.get("PREPARED_ACTORS") == "1":
        with prepared.open("rb") as image, (root / "📦️component.wasm").open("rb") as component:
            assert image.read(9) == b"SEMIOPA\0\x01"
            assert image.read(32) == digest(component).digest()
        dest = root / prepared.name
        shutil.copyfile(prepared, dest)
        with dest.open("rb") as image:
            model["preparedActor"] = dict(imageBytes=dest.stat().st_size, imageSha256=digest(image).hexdigest())
models = json.dumps(manifest,ensure_ascii=False)
env = generated / ("model-env.json" if not sys.argv[1:] else f"{sys.argv[1]}-env.json")
env.write_text(json.dumps(dict(SEMIO_PLUGIN_CATALOG=str(catalog), SEMIO_MCP_COMPONENT_MODELS=models)))
for flow in sys.argv[1:]:
    folder = Path(tempfile.mkdtemp(dir=generated,prefix="flow-"))
    fixture = ticket / f"🧪️flow-{flow}.jsonl"
    groups = {"e2e-note": [*range(1,28), *range(40,67)], "e2e-stdio": [28,29], "e2e-gis": range(30,40)}
    subsets = {"e2e-framework": [2,3,9,10,23,24], "e2e-saga":[2,3,11,*range(16,23)], "e2e-actions":[2,3,*range(11,16)], "e2e-rest":[2,3,*range(25,28),*range(40,67)]}
    if flow in groups or flow in subsets:
        rows = (ticket / "🧪️flow-e2e.jsonl").read_text().splitlines()
        assert sorted(n for group in groups.values() for n in group) == list(range(1, len(rows) + 1))
        fixture = folder / "calls.jsonl"
        selected = [json.loads(rows[n-1]) for n in (groups | subsets)[flow]]
        snapshot = json.loads(rows[5])
        if flow == "e2e-actions":
            def check_head(key):
                return [dict(selected[3], **{"as":key}),json.loads(rows[23].replace("fw5.preparedHandle", key+".preparedHandle")),snapshot]
            selected = [*selected[:3],snapshot,*selected[3:5],*check_head("edited"),selected[5],*check_head("undone"),selected[6],*check_head("redone")]
        if flow == "e2e-saga":
            cancel = [json.loads(rows[23].replace("fw5.preparedHandle", key+".preparedHandle")) for key in ("first","second")]
            selected = [*selected[:3],snapshot,*selected[3:7],snapshot,*cancel,*selected[7:],snapshot]
        for row in selected:
            if row.get("name") != "inference_events":
                row.pop("attempts", None)
                row.pop("interval", None)
        fixture.write_text("".join(json.dumps(row,ensure_ascii=False)+"\n" for row in selected))
    with (generated / f"model-{flow}.jsonl").open("w") as log:
        proc = subprocess.run([sys.executable,ticket / "🐍️probe-flow.py",fixture,"2400"],stdout=log,env=dict(os.environ,NATIVE_BINARY=binary,NATIVE_ENV=str(env),PROBE_FOLDER=str(folder),S_AGENT_BRIDGE_DIR=str(folder/"bridge"),PROBE_STDERR=str(generated/f"model-{flow}.err"),RUST_BACKTRACE="1"))
    print(flow,proc.returncode,(Path(log.name).read_text().splitlines() or ["empty"])[-1][:600],flush=True)
    if proc.returncode:
        sys.exit(proc.returncode)
    if flow in {"e2e-actions", "e2e-saga", "history-saga", "e2e-bim"}:
        results = [json.loads(line) for line in Path(log.name).read_text().splitlines()[:-1]]
        def replies(name):
            return [record["reply"] for record in results if record["call"]["name"] == name]
        if flow == "e2e-bim":
            analysis, destructive = [page["results"][0]["capabilityId"] for page in replies("capabilities_search")]
            assert analysis == "bim.s.bim.model@1/*#editor.cmd.analyseModel"
            assert destructive == "bim.s.bim.model@1/*#editor.cmd.clearConditions"
            assert replies("capabilities_describe")[0]["id"] == destructive
            assert replies("artifact_create")[0]["pluginId"] == "bim"
            assert replies("artifact_validate")[0]["valid"] is True
            snapshot, = replies("artifact_snapshot")
            assert all(snapshot["untrusted"]["content"][key] for key in ("packBase64", "sprBase64"))
            print(flow, "verified BIM content and command identity", flush=True)
            continue
        assert replies("capabilities_search")[0]["results"][0]["capabilityId"] == "note.s.note.note@1/*#editor.cmd.addBlock"
        images = [tuple(item["untrusted"]["content"][key] for key in ("packBase64","sprBase64")) for item in replies("artifact_snapshot")]
        if flow == "e2e-actions":
            original, edited, undone, redone = images
            invoke, = replies("action_invoke")
            before, after, undo, redo = [item["expectedRevision"]["headEditId"] for item in replies("action_prepare")]
            assert before == invoke["revisionBefore"]["headEditId"] == undo
            assert after == invoke["revisionAfter"]["headEditId"] == redo and after != before
            assert original != edited and edited != undone and undone != redone
            assert all(item["members"] == 1 and not item["warnings"] for item in replies("history_undo")+replies("history_redo"))
        elif flow == "e2e-saga":
            original, rolled_back, committed = images
            assert original == rolled_back and committed != original, "saga content mismatch"
        else:
            checkpoint, = [item for item in replies("action_prepare") if item.get("capabilityId") == "framework.commitCheckpoint"]
            assert checkpoint["preview"]["history"] == {"kind":"commitCheckpoint","message":"Review α"}
            assert len(images) == 2 and images[0] == images[1], "rejected saga changed the document"
        print(flow, "verified Note content and command identity", flush=True)
