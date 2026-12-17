import base64, hashlib, json, os, shutil, subprocess, sys, tempfile
from pathlib import Path

def digest(stream):
    result = hashlib.sha256()
    for chunk in iter(lambda: stream.read(1024 * 1024), b""):
        result.update(chunk)
    return result

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
output_dir = Path(os.environ.get("PROBE_OUTPUT_DIR", str(generated)))
output_dir.mkdir(parents=True, exist_ok=True)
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
env = output_dir / ("model-env.json" if not sys.argv[1:] else f"{sys.argv[1]}-env.json")
env.write_text(json.dumps(dict(SEMIO_PLUGIN_CATALOG=str(catalog), SEMIO_MCP_COMPONENT_MODELS=models)))
for flow in sys.argv[1:]:
    folder = Path(tempfile.mkdtemp(dir=output_dir,prefix="flow-"))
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
            revision_probe = next(row for row in map(json.loads, rows) if row.get("as") == "fw")
            def check_head(key):
                return [dict(revision_probe, **{"as":key}),json.loads(rows[23].replace("fw5.preparedHandle", key+".preparedHandle")),snapshot]
            selected = [*selected[:3],snapshot,*selected[3:5],*check_head("edited"),selected[5],*check_head("undone"),selected[6],*check_head("redone")]
        if flow == "e2e-saga":
            cancel = [json.loads(rows[23].replace("fw5.preparedHandle", key+".preparedHandle")) for key in ("first","second")]
            selected = [*selected[:3],snapshot,*selected[3:7],snapshot,*cancel,*selected[7:],snapshot]
        for row in selected:
            if row.get("name") != "inference_events":
                row.pop("attempts", None)
                row.pop("interval", None)
        fixture.write_text("".join(json.dumps(row,ensure_ascii=False)+"\n" for row in selected))
    if flow == "e2e-bim-deferred":
        rows = [json.loads(line) for line in (ticket / "🧪️flow-e2e-bim.jsonl").read_text().splitlines()]
        selected = [row for row in rows if row["name"] not in {"artifact_validate", "capabilities_describe"} and row.get("as") != "destructive"]
        fixture = folder / "calls.jsonl"
        fixture.write_text("".join(json.dumps(row, ensure_ascii=False) + "\n" for row in selected))
    with (output_dir / f"model-{flow}.jsonl").open("w") as log:
        proc = subprocess.run([sys.executable,ticket / "🐍️probe-flow.py",fixture,"2400"],stdout=log,env=dict(os.environ,NATIVE_BINARY=binary,NATIVE_ENV=str(env),PROBE_FOLDER=str(folder),S_AGENT_BRIDGE_DIR=str(folder/"bridge"),PROBE_STDERR=str(output_dir/f"model-{flow}.err"),PROBE_PROGRESS=str(output_dir/f"model-{flow}-progress.jsonl"),RUST_BACKTRACE="1"))
    print(flow,proc.returncode,(Path(log.name).read_text().splitlines() or ["empty"])[-1][:600],flush=True)
    if proc.returncode:
        sys.exit(proc.returncode)
    if flow in {"e2e-actions", "e2e-saga", "history-saga", "e2e-bim", "e2e-bim-deferred", "e2e-bim-mutation", "e2e-stdio-text", "e2e-stdio-dialects"}:
        results = [json.loads(line) for line in Path(log.name).read_text().splitlines()[:-1]]
        def replies(name):
            return [record["reply"] for record in results if record["call"]["name"] == name]
        if flow == "e2e-stdio-dialects":
            created = replies("artifact_create")
            editors = [
                "s.stdio.json@rfc8259/*#editor",
                "s.stdio.json@rfc8259/i-json#editor",
                "s.stdio.xml@1.0/*#editor",
                "s.stdio.xml@1.0/valid#editor",
            ]
            assert [row["appId"] for row in created] == editors
            assert all(row["pluginId"] == "stdio-text" and row["status"] == "SUCCEEDED" for row in created)
            artifacts = [row["artifactId"] for row in created]
            opened = replies("artifact_open")
            assert [row["artifactId"] for row in opened] == artifacts
            assert [row["sessionDocument"]["appId"] for row in opened] == editors
            assert all(row["sessionDocument"]["pluginId"] == "stdio-text" for row in opened)
            snapshots = replies("artifact_snapshot")
            assert [row["artifactId"] for row in snapshots] == artifacts
            for snapshot in snapshots:
                body = snapshot["untrusted"]["content"]
                for name in ("pack", "spr"):
                    raw = base64.b64decode(body[f"{name}Base64"], validate=True)
                    assert raw and len(raw) == snapshot[f"{name}Bytes"]
            print(flow, "verified all four editor coordinates and their persisted pairs", flush=True)
            continue
        if flow == "e2e-stdio-text":
            created, = replies("artifact_create")
            assert created["pluginId"] == "stdio-text" and created["appId"] == "s.stdio.txt@utf-8/*#editor"
            assert created["status"] == "SUCCEEDED"
            assert replies("artifact_validate")[0]["valid"] is True
            native, archive = replies("artifact_export")
            assert [native["format"], archive["format"]] == ["artifact:native","artifact:out"]
            for result in (native, archive):
                assert result["pluginId"] == "stdio-text"
                assert result["declaredExportFormats"] == ["s.stdio.txt@utf-8"]
                assert result["availablePorts"][:2] == ["artifact:native","artifact:out"]
            raw_file, raw_archive = (base64.b64decode(result["untrusted"]["content"]["contentBase64"], validate=True) for result in (native, archive))
            assert raw_file == b"" and native["contentBytes"] == 0
            assert raw_archive and len(raw_archive) == archive["contentBytes"]
            print(flow, "verified empty UTF-8 bytes and the owned archive", flush=True)
            continue
        if flow == "e2e-bim-mutation":
            capability = "bim.s.bim.model@1/*#editor.cmd.createEntity"
            prepared, = replies("action_prepare")
            invoked, = replies("action_invoke")
            before, after = replies("artifact_snapshot")
            assert replies("capabilities_describe")[0]["id"] == capability
            assert prepared["capabilityId"] == invoked["capabilityId"] == capability
            assert invoked["status"] == "SUCCEEDED"
            assert prepared["expectedRevision"] == invoked["revisionBefore"]
            assert invoked["revisionAfter"] != invoked["revisionBefore"]
            original, committed = (item["untrusted"]["content"] for item in (before, after))
            assert all(base64.b64decode(item["packBase64"], validate=True) for item in (original, committed))
            before_spr, after_spr = (base64.b64decode(item["sprBase64"], validate=True) for item in (original, committed))
            workset = next(row["call"]["arguments"]["input"]["name"] for row in results if row["call"]["name"] == "action_prepare").encode()
            assert workset not in before_spr and workset in after_spr and len(after_spr) > len(before_spr)
            print(flow, "verified BIM mutation, revision and persisted workset event", flush=True)
            continue
        if flow in {"e2e-bim", "e2e-bim-deferred"}:
            discovery = [page["results"][0]["capabilityId"] for page in replies("capabilities_search")]
            analysis = discovery[0]
            assert analysis == "bim.s.bim.model@1/*#editor.cmd.analyseModel"
            if flow == "e2e-bim":
                assert discovery[1:] == ["bim.s.bim.model@1/*#editor.cmd.clearConditions"]
                assert replies("capabilities_describe")[0]["id"] == discovery[1]
                assert replies("artifact_validate")[0]["valid"] is True
            prepared, = replies("action_prepare")
            invoked, = replies("action_invoke")
            assert prepared["capabilityId"] == analysis
            assert prepared["preview"]["untrusted"]["content"] is None
            assert prepared["preview"]["opsCount"]["document"] == 0
            assert invoked["capabilityId"] == analysis and invoked["status"] == "SUCCEEDED"
            command_output = invoked["untrusted"]["content"]
            assert command_output["previewedAction"] == "analyseModel" and int(command_output["jobSteps"]) > 0
            assert invoked["revisionBefore"] == prepared["expectedRevision"] == invoked["revisionAfter"]
            created, = replies("artifact_create")
            assert created["pluginId"] == "bim" and created["status"] == "SUCCEEDED"
            before, after = [item["untrusted"]["content"] for item in replies("artifact_snapshot")]
            for name in ("packBase64", "sprBase64"):
                assert base64.b64decode(before[name], validate=True) == base64.b64decode(after[name], validate=True) != b""
            print(flow, "verified BIM content and command identity", flush=True)
            continue
        assert replies("capabilities_search")[0]["results"][0]["capabilityId"] == "note.s.note.note@1/*#editor.cmd.addBlock"
        images = [tuple(item["untrusted"]["content"][key] for key in ("packBase64","sprBase64")) for item in replies("artifact_snapshot")]
        if flow == "e2e-actions":
            original, edited, undone, redone = images
            invoke, = replies("action_invoke")
            preparation, *observations = replies("action_prepare")
            assert [item["capabilityId"] for item in observations] == ["framework.createAlternative"] * 3
            before, after, undo, redo = [item["expectedRevision"]["headEditId"] for item in [preparation, *observations]]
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
