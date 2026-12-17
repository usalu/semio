"""Verify exact native MCP binding with retained Rust dependencies and a fixture child."""

from hashlib import file_digest, sha256
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile


ticket = Path(__file__).parent.resolve()
compiler, sdk, capsule = [Path(argument).resolve(strict=True) for argument in sys.argv[1:4]]
check_preview = sys.argv[4:] == ["--check-preview"]
check_queued_cancellation = sys.argv[4:] == ["--check-queued-cancellation"]
check_event_log = sys.argv[4:] == ["--check-event-log"]
check_capture = sys.argv[4:] == ["--check-capture"]
check_event_failure = sys.argv[4:] == ["--check-event-failure"]
check_reply_drop = sys.argv[4:] == ["--check-reply-drop"]
check_pressure_history = sys.argv[4:] == ["--check-pressure-history"]
check_task_plan = sys.argv[4:] == ["--check-task-plan"]
check_unique_members = sys.argv[4:] == ["--check-unique-members"]
check_task_admission = sys.argv[4:] == ["--check-task-admission"]
check_receipt_result = sys.argv[4:] == ["--check-receipt-result"]
check_result_contract = sys.argv[4:] == ["--check-result-contract"]
assert check_preview or check_queued_cancellation or check_event_log or check_capture or check_event_failure or check_reply_drop or check_pressure_history or check_task_plan or check_unique_members or check_task_admission or check_result_contract or check_receipt_result or not sys.argv[4:]
deps = capsule / "files"
roster = json.loads((capsule / "evidence.json").read_bytes())["files"]
archive_names = ("serde", "serde_json", "semio_framework_hash", "semio_framework_schema_validator")
direct = {}
for name in archive_names:
    archive, = deps.glob(f"lib{name}-*.rlib")
    artifacts = (archive.with_suffix(".rmeta"), archive)
    for artifact in artifacts:
        with artifact.open("rb") as stream:
            assert not artifact.is_symlink() and file_digest(stream, "sha256").hexdigest() == roster[artifact.name]
    direct[name] = [f"--extern={name}={artifact}" for artifact in artifacts]

modules = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules").resolve(strict=True)
mcp = modules / "🔌️mcp"
build = modules / "📚️library/🏗️build"
fixture_path = mcp / "🧪️tests/🧫️fixtures/remote-cache-status-mcp.json"
fixture = json.loads(fixture_path.read_bytes())
result_fixture = fixture_path.with_name("remote-cache-status-result.json")
vectors = json.loads((mcp / "🧪️tests/🧫️fixtures/🏗️build-surface.json").read_bytes())["vectors"]
vectors = [row for row in vectors if row["tool"] == fixture["tool"]]
schema = build / "🏃️execution/🧬️schema/🌐️remote-cache.json"
catalogue = build / "⚙️operations/🗜️runtime/🔣️.json"

with tempfile.TemporaryDirectory(prefix="remote-mcp-", dir=ticket / "🗑️generated") as temporary:
    scratch = Path(temporary)
    environment = dict(os.environ, SDKROOT=str(sdk), TMPDIR=temporary, TMP=temporary, TEMP=temporary,
                       OUT_DIR=temporary, SEMIO_REMOTE_STATUS_FIXTURE=str(fixture_path),
                       SEMIO_REMOTE_STATUS_RESULT_FIXTURE=str(result_fixture), SEMIO_LANGUAGE="en")
    target_lib = Path(subprocess.check_output([compiler, "--print", "target-libdir"], text=True).strip())
    linker = target_lib.parent / "bin/rust-lld"
    base = [compiler, "--edition=2021", f"-Ldependency={deps}", f"-Ldependency={scratch}",
            "-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={linker}"]
    env_keys = lambda names: [arg for name in names for arg in direct[name]]

    if check_task_plan:
        runner = mcp / "🔨️build-runner"
        task_fixture = runner / "task-plan.json"
        report_schema = build / "🧾️ci-report/🧬️schema/🔣️.json"
        subprocess.run(["node", "-e", """
            const assert=require('node:assert/strict');
            const read=path=>JSON.parse(require('node:fs').readFileSync(path));
            const fixture=read(process.argv[1]), schema=read(process.argv[2]);
            const validate=new (require('ajv'))({strict:false}).compile({
                definitions:schema.definitions, $ref:'#/definitions/DryRunPlan'
            });
            for(const row of fixture.cases){
                const plan=JSON.parse(JSON.stringify(fixture.base));
                let result=plan;
                if(row.form==='wrongShape') result={tasks:'not a graph',pad:'unused'.repeat(12)};
                if(row.form==='wrongDependency') plan.tasks.dependencies['fixture:build']=[42];
                if(row.form==='wrongIdentity') plan.tasks.tasks['fixture:build'].id='foreign:build';
                if(row.form==='partial') result=undefined;
                const state=row.cancelled?'cancelled':!row.complete?'incomplete':
                    !validate(result)||!Object.entries(result.tasks.tasks).every(([id,task])=>id===task.id)?'invalid':
                    Buffer.byteLength(JSON.stringify(result))>row.limit?'tooLarge':'valid';
                assert.equal(state,row.state,row.name);
            }
            console.log('Ajv verified authored task plan shapes and eight bounded reply outcomes');
        """, task_fixture, report_schema], env=environment, check=True)
        record_schema = Path("🧰️framework/🔨️modules/🏃️process/🧬️record-schema/🦀️.rs").resolve()
        harness = scratch / "task-plan.rs"
        harness.write_text("".join(
            "#[path = " + json.dumps(str(path), ensure_ascii=False) + f"] mod {module};\n"
            for module, path in (("record_schema", record_schema), ("result_preview", runner / "result_preview.rs"),
                                 ("task_plan", runner / "task_plan.rs"))
        ))
        test = scratch / "task-plan"
        subprocess.run([*base, "--crate-name=task_plan_test", "--test", *env_keys(("serde_json",)),
                        harness, "-o", test], check=True, env=environment)
        subprocess.run([test], check=True, env=environment)

    if check_capture:
        cases = json.loads(fixture_path.with_name("build-output.json").read_bytes())["cases"]
        for case in cases:
            data = "".join(case["chunks"]).encode()
            head = data[:case["headLimit"]]
            start = max(0, len(data) - case["tailLimit"])
            tail = data[start:]
            assert head == (bytes.fromhex(case["headHex"]) if "headHex" in case else case["head"].encode()), case
            assert tail.decode(errors="replace").replace("\x00", "") == case["tail"], case
            assert len(data) == case["bytes"] and (len(tail) < len(data)) == case["truncated"], case
            assert len(data) - max(len(head), start) == case["ringBytes"], case
        print(f"Python verified {len(cases)} stream capture and retained byte vectors", flush=True)
        capture_module = scratch / "capture-test.rs"
        capture_module.write_text("#[path = " + json.dumps(str(mcp / "🏃️process/capture.rs"), ensure_ascii=False)
                                  + "] mod capture;\n")
        capture = scratch / "capture"
        subprocess.run([*base, "--crate-name=capture_test", "--test", *env_keys(("serde_json",)),
                        capture_module, "-o", capture], check=True, env=environment)
        subprocess.run([capture], check=True, env=environment)

    if check_preview:
        runner = mcp / "🔨️build-runner"
        previews = json.loads((runner / "result-preview.json").read_bytes())
        for case in previews:
            compact = json.dumps(case["data"], ensure_ascii=False, sort_keys=True, separators=(",", ":"))
            pretty = json.dumps(case["data"], ensure_ascii=False, sort_keys=True, indent=2)
            assert len(compact.encode()) == case["compactBytes"], case
            assert pretty.encode()[:case["maxBytes"]].decode(errors="ignore") == case["preview"], case
        print(f"Python JSON verified {len(previews)} compact and UTF-8 preview vectors", flush=True)
        preview = scratch / "preview"
        preview_module = scratch / "preview.rs"
        preview_module.write_text("#[path = " + json.dumps(str(runner / "result_preview.rs"), ensure_ascii=False)
                                  + "] mod result_preview;\n")
        subprocess.run([*base, "--test", *env_keys(("serde_json",)), preview_module,
                        "-o", preview], check=True, env=environment)
        subprocess.run([preview], check=True, env=environment)

    def library(name, source, needs):
        output = scratch / f"lib{name}.rlib"
        subprocess.run([*base, "--crate-name", name, "--crate-type=rlib", source,
                        *env_keys(needs), "-o", output], check=True, env=environment)
        direct[name] = [f"--extern={name}={output}"]

    (scratch / "build-patterns.rs").write_text('{ let _ = pattern; panic!("fixture used an undeclared argument pattern") }')
    catalogue_module = scratch / "catalogue.rs"
    catalogue_module.write_text("pub const JSON: &str = include_str!(" + json.dumps(str(catalogue), ensure_ascii=False) + ");")
    library("semio_framework_repo_build_catalogue", catalogue_module, ())
    library("semio_framework_repo_mcp_wire", mcp / "🪢️wire/🦀️.rs", archive_names[:3])
    if check_task_admission:
        from threading import BoundedSemaphore

        task_fixture = fixture_path.with_name("⏳️tasks.json")
        subprocess.run(["node", "-e", """
            const assert = require('node:assert/strict');
            const read = path => JSON.parse(require('node:fs').readFileSync(path));
            const schema = read(process.argv[2]).definitions.Limits;
            const validate = new (require('ajv'))().compile(schema);
            assert(validate(read(process.argv[1]).workerAdmission.limits));
            assert.equal(schema.properties.maxHandlers.default, 8);
            assert.equal(schema.properties.maxTasks.default, 1024);
            console.log('Ajv validated the worker-admission configuration against the authored Limits schema');
        """, task_fixture, mcp / "🧬️schema/🔣️.json"], check=True, env=environment)
        fixture = json.loads(task_fixture.read_bytes())["workerAdmission"]
        workers = BoundedSemaphore(fixture["limits"]["maxHandlers"])
        assert workers.acquire(blocking=False) == fixture["firstAccepted"]
        assert workers.acquire(blocking=False) == fixture["overflowAccepted"]
        assert (not workers.acquire(blocking=False)) == fixture["cancelledWorkerOccupiesSlot"]
        workers.release()
        assert workers.acquire(blocking=False) == fixture["afterExitAccepted"]
        workers.release()
        print("Python's bounded semaphore agreed with the independent worker-admission fixture", flush=True)
        task_tests = scratch / "task-admission"
        subprocess.run([*base, "--crate-name=semio_framework_repo_mcp", "--test",
                        *env_keys(tuple(direct)), mcp / "🦀️.rs", "-o", task_tests], check=True, env=environment)
        subprocess.run([task_tests, "task_tests::", "--test-threads=1"], check=True, env=environment)
        raise SystemExit(0)
    library("semio_framework_repo_mcp", mcp / "🦀️.rs", tuple(direct))
    if check_reply_drop:
        from runpy import run_path
        peer_drop = scratch / "peer-drop"
        subprocess.run([*base, *env_keys(("semio_framework_repo_mcp",)),
                        ticket / "mcp-reply-peer-drop-probe.rs", "-o", peer_drop], check=True, env=environment)
        run_path(ticket / "mcp-reply-peer-drop-proof.py")["verify"](
            peer_drop, scratch, fixture_path.with_name("reply-peer-drop.json"), environment)
    if check_queued_cancellation or check_event_failure:
        cancellation = scratch / "cancellation"
        subprocess.run([*base, *env_keys(("semio_framework_repo_mcp",)),
                        ticket / "mcp-queued-cancellation-probe.rs", "-o", cancellation], check=True, env=environment)
    if check_queued_cancellation:
        from runpy import run_path
        run_path(ticket / "mcp-queued-cancellation-proof.py")["verify"](
            cancellation, scratch, fixture_path.with_name("queued-request-cancellation.json"), environment)
    if check_event_failure:
        case = json.loads(fixture_path.with_name("event-log-unavailable.json").read_bytes())
        sequence = [
            {"id": case["initializeId"], "method": "initialize",
             "params": {"protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": {"name": "limit", "version": "1"}}},
            {"method": "notifications/initialized", "params": {}},
            {"id": case["requestId"], "method": "tools/call",
             "params": {"name": "echo", "arguments": {"text": "withheld"}}},
        ]
        reply = subprocess.run([cancellation, "--event-log-unavailable", str(case["maxEvents"])],
                               input="".join(json.dumps({"jsonrpc": "2.0", **frame}) + "\n" for frame in sequence),
                               cwd=scratch, env=environment, capture_output=True, encoding="utf-8", timeout=10, check=True)
        initialize, *responses = map(json.loads, reply.stdout.splitlines())
        assert initialize["id"] == case["initializeId"] and "result" in initialize, initialize
        assert responses == [{"jsonrpc": "2.0", "id": case["requestId"],
                              "error": {"code": case["errorCode"], "message": case["message"]}}], responses
        print("Python verified the same-ID wire error when append could not record the response", flush=True)
    binary = scratch / "remote-mcp"
    subprocess.run([*base, *env_keys(("semio_framework_repo_mcp", "serde_json")),
                    ticket / "remote-cache-status-mcp-probe.rs", "-o", binary], check=True, env=environment)
    if check_pressure_history:
        from runpy import run_path
        capacity_vectors = json.loads((fixture_path.with_name("🏗️build-surface.json")).read_bytes())["vectors"]
        capacity_vectors = [row for row in capacity_vectors if row["tool"] == "capacity_status"]
        warden = Path("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧬️schema/🔣️.json").resolve()
        run_path(ticket / "pressure-history-mcp-proof.py")["verify"](
            binary, scratch, fixture_path.with_name("pressure-history-mcp.json"), capacity_vectors, warden, environment)
        fallback = build / "🌡️host-capacity/⌨️command/🟦️.ts"
        refusal = subprocess.check_output(["bun", ticket / "pressure-history-managed-fallback.ts", fallback],
                                          env=environment, text=True, timeout=15)
        expected = json.loads(fixture_path.with_name("pressure-history-mcp.json").read_bytes())["unavailable"]
        assert json.loads(refusal) == expected
        print("Managed fallback returned the explicit state without a host sample")

    messages = [
        {"jsonrpc": "2.0", "id": 0, "method": "initialize",
         "params": {"protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": {"name": "remote-status", "version": "1"}}},
        {"jsonrpc": "2.0", "method": "notifications/initialized", "params": {}},
        {"jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {}},
    ]

    if check_receipt_result:
        receipt = json.loads((mcp / "🔨️build-runner/action-receipt.json").read_bytes())
        observed, failures = [], []
        for row in receipt["reports"] + receipt["wire"]:
            if "limit" in row:
                continue
            payload = row.get("replace", receipt["report"])
            if isinstance(payload, dict):
                payload = {**payload, **row.get("set", {})}
                if "remove" in row:
                    payload.pop(row["remove"])
            raw = row.get("raw", json.dumps(payload, ensure_ascii=False))
            request = {"jsonrpc":"2.0","id":2,"method":"tools/call",
                       "params":{"name":"cache_status","arguments":{"language":"en","tool":"semio","tasks":True,**receipt["request"]}}}
            reply = subprocess.run([binary],cwd=scratch,env={**environment,"SEMIO_RECEIPT_FIXTURE":raw,
                                   "SEMIO_RECEIPT_MODE":row.get("mode","report")},
                                   input="".join(json.dumps(message)+"\n" for message in [*messages,request]),
                                   capture_output=True,encoding="utf-8",timeout=20,check=True)
            frames = {message["id"]:message for message in map(json.loads,reply.stdout.splitlines()) if "id" in message}
            registered, = (tool for tool in frames[1]["result"]["tools"] if tool["name"]=="cache_status")
            result = frames[2]["result"]
            data = result["structuredContent"]
            expected = row.get("result")
            ok = row["accepted"]
            if not ok and expected is None and row.get("exit",0)==0:
                expected = "invalid-output-contract"
            if (data.get("resultCode"),data["ok"],data["exitCode"],result.get("isError",False)) != (expected,ok,row.get("exit",0),not ok):
                failures.append((row["name"],data))
            if ok and data["ok"]:
                assert data["data"] == payload and data["stdout"] == "", (row,data)
            if row.get("exit",0):
                assert "fixture refused" in data["stderr"], (row,data)
            if expected == "incomplete-output" and data.get("resultCode")==expected:
                assert data["dataOmitted"] == 129*65536 + len(raw.encode()) + 1 and data["truncated"]["stdout"], data
            if expected and data.get("resultCode")==expected:
                assert "data" not in data and data["stdout"]=="", (row,data)
            observed.append({"case":row,"output":data,"payload":payload})
        authored = build / "🔧️tools/🐙️semio/🧬️schema/🔣️.json"
        proof = scratch / "receipt-observed.json"
        proof.write_text(json.dumps({"schema":registered["outputSchema"],"observed":observed,"request":receipt["request"]}))
        subprocess.run(["node","-e", """
            const assert=require('node:assert/strict');
            const read=name=>JSON.parse(require('node:fs').readFileSync(name,'utf8'));
            const authored=read(process.argv[1]), proof=read(process.argv[2]);
            const ajv=new (require('ajv'))({strict:false});
            const receipt=ajv.compile({definitions:authored.definitions,$ref:'#/definitions/ActionReceiptReport'});
            const envelope=ajv.compile(proof.schema);
            for(const {case:row,output,payload} of proof.observed) {
                assert(envelope(output),ajv.errorsText(envelope.errors));
                if(row.raw || row.mode==='truncated' || row.exit) continue;
                assert.equal(receipt(payload) && payload.task===proof.request.task && payload.key===proof.request.action_key,row.accepted,row.name);
            }
            console.log('Ajv and independent request matching checked authored action receipts');
        """, authored,proof],env=environment,check=True)
        assert not failures, [(name,data.get("resultCode"),data.get("ok")) for name,data in failures]
        print(f"Native MCP matched {len(observed)} exact action-receipt result cases")
        raise SystemExit(0)

    if check_result_contract:
        status_cases = json.loads(result_fixture.read_bytes())
        observed = []
        failures = []
        for case in status_cases["cases"]:
            request = {"jsonrpc":"2.0","id":2,"method":"tools/call",
                       "params":{"name":fixture["tool"],"arguments":{"language":"en"}}}
            reply = subprocess.run([binary],cwd=scratch,env={**environment,"SEMIO_REMOTE_STATUS_MODE":case["input"]},
                                   input="".join(json.dumps(row)+"\n" for row in [*messages,request]),
                                   capture_output=True,encoding="utf-8",timeout=20,check=True)
            frames = {row["id"]:row for row in map(json.loads,reply.stdout.splitlines()) if "id" in row}
            registered, = (tool for tool in frames[1]["result"]["tools"] if tool["name"]==fixture["tool"])
            result = frames[2]["result"]
            data = result["structuredContent"]
            expected = case["result"]
            payload = fixture["report"] if case["input"]=="base" else status_cases["configured"]
            assert data["exitCode"]==case["exit"] and data["command"]==["repo","remote-cache","status","--json"], (case,data)
            if expected=="valid":
                assert data["ok"] and not result.get("isError",False) and data["data"]==payload and data["stdout"]=="", (case,data)
            elif expected=="child-failure":
                assert not data["ok"] and result["isError"] and "fixture refused" in data["stderr"] and "resultCode" not in data, (case,data)
            elif data["ok"] or not result.get("isError",False) or data.get("resultCode")!=expected or "data" in data or data["stdout"]:
                failures.append((case["mode"],expected,{key:data.get(key) for key in ("ok","resultCode","dataOmitted","truncated")}))
            else:
                if case["input"] in {"oversized","truncated"}:
                    report = json.loads(json.dumps(payload))
                    if case["input"]=="oversized":
                        report["renderings"]["semio"]["applied"]=["x"*262144]
                    expected_bytes = len(json.dumps(report,separators=(",",":"),ensure_ascii=False).encode())
                    if case["input"]=="truncated":
                        expected_bytes += 129*65536 + 1
                    assert data["dataOmitted"]==expected_bytes and "pass file" not in data.get("hint",""), (case,data)
                    assert data["truncated"]["stdout"], (case,data)
            observed.append({"case":case,"result":data})
        compiled = scratch/"result-observed.json"
        compiled.write_text(json.dumps({"schema":registered["outputSchema"],"observed":observed,"base":fixture["report"]}))
        subprocess.run(["node","-e","""
            const assert=require('node:assert/strict');
            const read=name=>JSON.parse(require('node:fs').readFileSync(name,'utf8'));
            const authored=read(process.argv[1]), neutral=read(process.argv[2]), observed=read(process.argv[3]);
            const ajv=new (require('ajv'))({strict:false});
            const status=ajv.compile({definitions:authored.definitions,$ref:'#/definitions/Status'});
            const envelope=ajv.compile(observed.schema);
            const mutate=(change)=>{const copy=JSON.parse(JSON.stringify(neutral.configured));change(copy);return copy;};
            assert(status(observed.base) && status(neutral.configured), ajv.errorsText(status.errors));
            for(const report of [1,{foreign:"untrusted"},
                mutate(row=>row.contract.instance="cas"),
                mutate(row=>row.renderings["?:foreign"]=row.renderings.semio)]) assert(!status(report));
            for(const {case:row,result} of observed.observed) {
                assert(envelope(result),ajv.errorsText(envelope.errors));
                if(row.result==='valid') assert(status(result.data),ajv.errorsText(status.errors));
            }
            console.log('Ajv verified authored remote-cache reports and current MCP envelopes');
        """,schema,result_fixture,compiled],env=environment,check=True)
        assert not failures, failures
        assert set(registered["outputSchema"]["properties"]["resultCode"]["enum"])=={
            "incomplete-output","output-too-large","invalid-output-contract","output-validator-unavailable"
        }
        print(f"Native MCP matched {len(observed)} remote-cache status result cases")
        raise SystemExit(0)
    if check_unique_members:
        cases = json.loads(fixture_path.with_name("request-member-uniqueness.json").read_bytes())

        def unique_object(entries):
            unique = dict(entries)
            if len(unique) != len(entries):
                raise ValueError("duplicate request member")
            return unique

        for case in cases["cases"]:
            raw = case["request"]
            trace = scratch / case["id"]
            try:
                json.loads(raw, object_pairs_hook=unique_object)
                duplicate = False
            except ValueError:
                duplicate = True
            assert duplicate == case["duplicate"], case["id"]
            handshake = "".join(json.dumps(row) + "\n" for row in messages[:2])
            reply = subprocess.run([binary], cwd=scratch, input=handshake + raw + "\n",
                                   env={**environment, "SEMIO_REMOTE_STATUS_TRACE": str(trace)},
                                   capture_output=True, encoding="utf-8", timeout=20, check=True)
            frames = list(map(json.loads, reply.stdout.splitlines()))
            assert len(frames) == 2, (case["id"], frames)
            observed = frames[-1]
            if duplicate:
                assert observed == {"jsonrpc": "2.0", "id": None, "error": cases["error"]}, (
                    case["id"], observed, trace.read_text() if trace.exists() else None)
            else:
                assert observed["id"] == case["replyId"] and "result" in observed, (case["id"], observed)
            assert (trace.read_text().splitlines() if trace.exists() else []) == (
                [case["childLanguage"]] if "childLanguage" in case else []), case["id"]
        print(f"Native MCP and Python agreed on object member uniqueness for {len(cases['cases'])} wire requests")
        raise SystemExit(0)
    for index, row in enumerate(vectors, 2):
        messages.append({"jsonrpc": "2.0", "id": index, "method": "tools/call",
                         "params": {"name": fixture["tool"], "arguments": row["arguments"]}})
    event_path = scratch / "events.jsonl"
    if check_event_log:
        environment["SEMIO_MCP_EVENT_PROOF"] = str(event_path)
    child_trace = scratch / "remote-status-child.log"
    environment["SEMIO_REMOTE_STATUS_TRACE"] = str(child_trace)
    reply = subprocess.run([binary], cwd=scratch, env=environment, input="".join(json.dumps(row) + "\n" for row in messages),
                           capture_output=True, encoding="utf-8", timeout=20, check=True)
    results = {row["id"]: row for row in map(json.loads, reply.stdout.splitlines()) if "id" in row}
    if check_event_log:
        previous = ""
        records = []
        for sequence, line in enumerate(event_path.read_bytes().splitlines(), 1):
            event = json.loads(line)
            suffix = b',"hash":"' + event["hash"].encode() + b'"}'
            assert line.endswith(suffix)
            assert event["sequence"] == sequence and event.get("previous", "") == previous
            previous = sha256(line[:-len(suffix)] + b',"hash":""}').hexdigest()
            assert previous == event["hash"]
            records.append(event)
        assert [row["payload"] for row in records if row["kind"] == "request.received"] == [row for row in messages if "id" in row]
        assert [row["payload"] for row in records if row["kind"] == "response.sent"] == list(results.values())
        print(f"Python verified all {len(records)} event digests and routed payloads", flush=True)
    tool, = (tool for tool in results[1]["result"]["tools"] if tool["name"] == fixture["tool"])
    assert tool["annotations"]["readOnlyHint"]
    assert not {"json", "dry_run"} & tool["inputSchema"]["properties"].keys()
    accepted = []
    for index, vector in enumerate(vectors, 2):
        row = results[index]
        if not vector["valid"]:
            assert "error" in row or row.get("result", {}).get("isError"), row
            if None in vector["arguments"].values():
                assert "must not be null" in row["result"]["content"][0]["text"], row
            continue
        data = row["result"]["structuredContent"]
        assert data["ok"] and data["command"] == ["repo", *vector["argv"]], data
        assert data["stdout"] == "" and data["data"] == fixture["report"], data
        accepted.append(data["data"])
    assert child_trace.read_text().splitlines() == [
        row.get("environment", {}).get("SEMIO_LANGUAGE", "en") for row in vectors if row["valid"]
    ]
    compiled = scratch / "observed.json"
    compiled.write_text(json.dumps({"input": tool["inputSchema"], "vectors": vectors, "reports": accepted}))
    subprocess.run(["node", "-e", """
        const assert = require('node:assert/strict');
        const fs = require('node:fs');
        const Ajv = require('ajv');
        const authored = JSON.parse(fs.readFileSync(process.argv[1]));
        const observed = JSON.parse(fs.readFileSync(process.argv[2]));
        const ajv = new Ajv({strict: false});
        const input = ajv.compile(observed.input);
        const report = ajv.compile({definitions: authored.definitions, $ref: '#/definitions/Status'});
        for (const row of observed.vectors) assert.equal(input(row.arguments), row.valid, row.id);
        for (const row of observed.reports) assert(report(row), ajv.errorsText(report.errors));
        console.log('Native stdio emitted the bound JSON status and Ajv verified its inputs and report');
    """, schema, compiled], env=environment, check=True)
