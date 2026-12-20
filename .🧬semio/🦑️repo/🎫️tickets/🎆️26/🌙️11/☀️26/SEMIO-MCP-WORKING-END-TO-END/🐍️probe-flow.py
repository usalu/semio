"""🔬️ Scripted flow over a fresh semio MCP server: calls.jsonl lines may carry `"as": "name"` to keep the reply and use `"${name.path.to.field}"` in later arguments.

`${run}` names a unique id of this run, so artifacts it creates never collide with an earlier run in the same folder.

Calls may carry `"expect": "ok"` or an error code (e.g. `"PRECONDITION_FAILED"`); the run ends with a pass/fail summary and exits non-zero on any failed expectation or skipped call.\n\nCalls may carry `attempts`/`interval` plus `until` (substring the reply must contain; default: no error) to poll until a refreshed server answers.\n\nHub-bound mode: `HUB_URL`, `HUB_SPACE` and `HUB_CREDENTIAL_FILE` (all three; `eval "$(python3 🐍️hub-credential.py)"` against a running `repo run os-hub:dev` prints them) swap the gateway's `--folder` for `--hub --space --credential-file`.

Usage: python3 🐍️probe-flow.py flow.jsonl [timeout_seconds]
"""
import atexit, json, os, re, signal, subprocess, sys, threading, time, queue
from pathlib import Path

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, *[".."] * 7))
ARGS = json.load(open(os.path.join(ROOT, ".mcp.json")))["mcpServers"]["semio"]


def reply_data(reply):
    result = reply.get("result", {})
    return result.get("structuredContent") or result


def outcome(reply):
    """🎯 The call's verdict: `ok` or the reply's error code."""
    data = reply_data(reply) if "result" in reply else {}
    if "result" in reply and not reply["result"].get("isError"):
        return "ok"
    code = data.get("code") if isinstance(data, dict) else None
    error = reply.get("error")
    gateway = error.get("data", {}).get("gatewayCode") if isinstance(error, dict) and isinstance(error.get("data"), dict) else None
    return code or gateway or str(error or "error")


def lookup(saved, path):
    node = saved
    try:
        for part in path.split("."):
            node = node[int(part)] if isinstance(node, list) else node[part]
    except (KeyError, IndexError, ValueError, TypeError):
        return f"<missing {path}>"
    return node


def substitute(value, saved):
    if isinstance(value, str):
        whole = re.fullmatch(r"\$\{([^}]+)\}", value)
        if whole:
            return lookup(saved, whole.group(1))
        return re.sub(r"\$\{([^}]+)\}", lambda match: str(lookup(saved, match.group(1))), value)
    if isinstance(value, list):
        return [substitute(item, saved) for item in value]
    if isinstance(value, dict):
        return {key: substitute(item, saved) for key, item in value.items()}
    return value


def hub_bound(args):
    """🔗 The gateway args with `--folder <dir>` replaced by the `HUB_*` binding, when all three are set."""
    hub = [os.environ.get(name) for name in ("HUB_URL", "HUB_SPACE", "HUB_CREDENTIAL_FILE")]
    if not any(hub):
        return args
    if not all(hub):
        sys.exit("HUB_URL, HUB_SPACE and HUB_CREDENTIAL_FILE must be set together")
    at = args.index("--folder")
    return [*args[:at], "--hub", hub[0], "--space", hub[1], "--credential-file", hub[2], *args[at + 2:]]


def configured_args(args, native_only=False):
    """🗂️ Binds the configured gateway to this probe's isolated workspace."""
    args = list(args)
    if native_only and "--catalog-target" in args:
        at = args.index("--catalog-target")
        del args[at:at + 2]
    folder = os.environ.get("PROBE_FOLDER")
    if folder:
        args[args.index("--folder") + 1] = folder
    return hub_bound(args)


def wait_for_publication(log_path, previous, proc, deadline, native_only=False):
    """🧾️ Wait for the new native publication or a terminal native staging result."""
    prefix = b"[semio-os-mcp] serving-publication "
    staging_failure = rb"\[semio-os-mcp\] refresh failed: staging exited with status [1-9][0-9]*\n"
    restart_message = b"Ending this attempt so the command restarts with fresh inputs."
    restarting = False
    with open(log_path, "rb") as diagnostics:
        while time.monotonic() < deadline and proc.poll() is None:
            start = diagnostics.tell()
            line = diagnostics.readline()
            if not line.endswith(b"\n"):
                diagnostics.seek(start)
                time.sleep(0.25)
                continue
            if restart_message in line:
                restarting = True
            if native_only and re.fullmatch(staging_failure, line):
                if not restarting:
                    return None, line.decode().strip()
                restarting = False
            if line.startswith(prefix):
                try:
                    receipt = json.loads(line[len(prefix):])
                except ValueError:
                    continue
                if isinstance(receipt, dict) and re.fullmatch(r"[a-f0-9]{64}", str(receipt.get("digest"))) and receipt["digest"] != previous and type(receipt.get("nativePid")) is int and receipt["nativePid"] > 0:
                    return receipt, None
    return None, None


def retire_child(proc):
    """🧹 Close this probe's gateway and reap it."""
    if proc.poll() is not None:
        return
    if proc.stdin is not None and not proc.stdin.closed:
        proc.stdin.close()
    try:
        proc.wait(timeout=5)
    except subprocess.TimeoutExpired:
        proc.terminate()
        try:
            proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            proc.kill()
            proc.wait()


def interrupted(_signal, _frame):
    raise SystemExit(143)


def request_progress(message, request_id):
    """📈 Read only progress for the live probe request."""
    params = message.get("params")
    if message.get("method") != "notifications/progress" or not isinstance(params, dict):
        return None
    amount = params.get("progress")
    if params.get("progressToken") != f"probe-{request_id}" or type(amount) not in (int, float):
        return None
    return {"requestId": request_id, "progress": amount, "total": params.get("total"), "message": params.get("message")}


def retryable_model_reply(data, cause, catalog_receipt=None):
    """🔁️ Recognizes a declared transient model prerequisite or an exact catalog turnover."""
    if not isinstance(data, dict) or data.get("retryable") is not True:
        return False
    details = data.get("details")
    if not isinstance(details, dict):
        return False
    if details.get("cause") == cause:
        return True
    return (
        cause == "model-missing"
        and catalog_receipt is not None
        and details.get("cause") == "model-build-failed"
        and details.get("reason") == f"Physical file observation: changed: {catalog_receipt}"
    )


def main():
    calls = [json.loads(line) for line in open(sys.argv[1]) if line.strip() and not line.startswith("#")]
    timeout = float(sys.argv[2]) if len(sys.argv) > 2 else 600
    model_attempts = os.environ.get("PROBE_MODEL_ATTEMPTS")
    if model_attempts is not None:
        if not re.fullmatch(r"[1-9][0-9]{0,3}", model_attempts):
            sys.exit("PROBE_MODEL_ATTEMPTS requires a positive retry count below 10000")
        for call in calls:
            if call.get("retryCause") == "model-missing":
                call["attempts"] = int(model_attempts)
    previous_publication = os.environ.get("PROBE_PREVIOUS_PUBLICATION")
    if previous_publication and (os.environ.get("NATIVE_BINARY") or not re.fullmatch(r"[a-f0-9]{64}", previous_publication)):
        sys.exit("PROBE_PREVIOUS_PUBLICATION requires a SHA-256 digest and the configured launch")
    native_only = os.environ.get("PROBE_NATIVE_ONLY") == "1"
    if native_only and (not previous_publication or len(calls) != 1 or calls[0].get("name") != "context_resolve"):
        sys.exit("PROBE_NATIVE_ONLY requires one context_resolve call and the prior serving digest")
    catalog_receipt = None
    if os.environ.get("PROBE_RETRY_CATALOG_CHANGE") == "1":
        if native_only or os.environ.get("NATIVE_BINARY"):
            sys.exit("PROBE_RETRY_CATALOG_CHANGE requires the stock catalog launcher")
        flags = ARGS["args"]
        catalog_receipt = Path(ROOT, flags[flags.index("--catalog") + 1], "🧾️receipt.json").resolve()
    command = [ARGS["command"], *configured_args(ARGS["args"], native_only)]
    env = {**os.environ, **ARGS.get("env", {})}
    if os.environ.get("NATIVE_BINARY"):
        flags = ARGS["args"]
        pick = lambda name: flags[flags.index(name) + 1]
        policy = os.path.join(os.path.dirname(os.path.join(ROOT, pick("--operation-policy"))), "🏛️host-driver-policy.json")
        command = [os.environ["NATIVE_BINARY"], *hub_bound(["stdio", "--folder", os.environ.get("PROBE_FOLDER", pick("--folder")), "--scopes", pick("--scopes"), "--operation-policy", pick("--operation-policy"), "--host-driver-policy", policy])]
        env.update(json.load(open(os.environ["NATIVE_ENV"])))
    stderr_path = os.environ.get("PROBE_STDERR") or os.path.join(HERE, "🗑️generated", "probe-stderr.txt")
    proc = subprocess.Popen(command, cwd=ROOT, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=open(stderr_path, "w"), text=True, bufsize=1)
    atexit.register(retire_child, proc)
    lines = queue.Queue()
    def receive_lines():
        for line in proc.stdout:
            lines.put(line)
    threading.Thread(target=receive_lines, daemon=True).start()
    progress_output = os.environ.get("PROBE_PROGRESS")
    progress_log = open(progress_output, "w", encoding="utf-8", buffering=1) if progress_output else None
    if progress_log:
        atexit.register(progress_log.close)

    def send(obj):
        try:
            proc.stdin.write(json.dumps(obj) + "\n")
            proc.stdin.flush()
        except BrokenPipeError:
            sys.exit(f"the gateway exited (status {proc.poll()}); see the stderr file")

    def send_call(call, request_id):
        if "method" in call:
            send({"jsonrpc": "2.0", "id": request_id, "method": call["method"], "params": call["params"]})
            return
        params = {"name": call["name"], "arguments": call["arguments"]}
        if progress_log:
            params["_meta"] = {"progressToken": f"probe-{request_id}"}
        send({"jsonrpc": "2.0", "id": request_id, "method": "tools/call", "params": params})

    def wait(id_, deadline):
        while time.monotonic() < deadline:
            try:
                msg = json.loads(lines.get(timeout=1))
            except queue.Empty:
                if proc.poll() is not None:
                    sys.exit(f"gateway exited while waiting for request {id_} (status {proc.returncode})")
                continue
            except ValueError:
                continue
            if msg.get("id") == id_:
                return msg
            if progress_log and (progress := request_progress(msg, id_)):
                progress_log.write(json.dumps({**progress, "seconds": round(time.monotonic() - started_flow, 3)}) + "\n")
        return {"error": "timeout"}

    started_flow = time.monotonic()
    deadline = started_flow + timeout
    send({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "probe", "version": "0"}}})
    initialized = wait(0, deadline)
    if outcome(initialized) != "ok" or not isinstance(initialized.get("result"), dict) or not isinstance(initialized["result"].get("protocolVersion"), str):
        sys.exit(f"gateway initialization failed: {initialized}")
    send({"jsonrpc": "2.0", "method": "notifications/initialized"})
    if previous_publication:
        context = {"name": "context_resolve", "arguments": {"locale": "en"}}
        attempt = 0
        while True:
            request_id = f"retained-context-{attempt}"
            send_call(context, request_id)
            retained = wait(request_id, deadline)
            if outcome(retained) == "ok":
                print(json.dumps({"retainedContext": reply_data(retained)}, ensure_ascii=False), flush=True)
                break
            if time.monotonic() + 2 >= deadline:
                sys.exit(f"retained gateway context failed: {retained}")
            attempt += 1
            time.sleep(2)
        publication, staging_failure = wait_for_publication(stderr_path, previous_publication, proc, deadline, native_only)
        if publication is None:
            sys.exit(staging_failure or "The configured gateway did not serve a new native publication before the deadline")
        print(json.dumps({"publication": publication}), flush=True)
    saved, passed, failed, skipped = {"run": time.strftime("%Y%m%d%H%M%S")}, 0, [], []
    for i, call in enumerate(calls, 1):
        if time.monotonic() >= deadline:
            failed.append(f"Flow deadline expired before call #{i}. {len(calls) - i + 1} calls remain.")
            break
        call = {**call, "arguments": substitute(call.get("arguments", {}), saved), "params": substitute(call.get("params", {}), saved)}
        missing = re.findall(r"<missing [^>]+>", json.dumps([call["arguments"], call["params"]], ensure_ascii=False))
        if missing:
            skipped.append(i)
            print(json.dumps({"call": {"name": call.get("name") or call.get("method"), "arguments": call["arguments"]}, "skipped": "unresolved references", "missing": missing}, ensure_ascii=False), flush=True)
            continue
        send_call(call, i)
        started = time.monotonic()
        reply = wait(i, deadline)
        attempts = 0
        def final(reply):
            data = reply_data(reply) if "result" in reply else {}
            if "retryCause" in call:
                return not retryable_model_reply(data, call["retryCause"], catalog_receipt)
            return isinstance(data, dict) and data.get("retryable") is False or ("expect" in call and "until" not in call and outcome(reply) == call["expect"])

        def reached(reply):
            return call["until"] in json.dumps(reply, ensure_ascii=False) if "until" in call else not reply.get("result", {}).get("isError") and "error" not in reply

        while time.monotonic() + call.get("interval", 20) < deadline and attempts < call.get("attempts", 0) and not final(reply) and not reached(reply):
            attempts += 1
            time.sleep(call.get("interval", 20))
            i2 = 100000 + i * 1000 + attempts
            send_call(call, i2)
            reply = wait(i2, deadline)
        if "as" in call:
            saved[call["as"]] = reply_data(reply)
        verdict = outcome(reply)
        if "until" in call and not reached(reply):
            failed.append(f"#{i} {call.get('name') or call.get('method')}: until {call['until']} never matched within {call.get('attempts', 0)} attempt(s)")
        elif "expect" in call:
            if verdict == call["expect"]:
                passed += 1
            else:
                failed.append(f"#{i} {call.get('name') or call.get('method')}: expected {call['expect']}, got {verdict}")
        elif verdict != "ok":
            failed.append(f"#{i} {call.get('name') or call.get('method')}: unexpected {verdict}")
        shown = {"name": call.get("name") or call.get("method"), "arguments": call["arguments"]}
        print(json.dumps({"call": shown, "seconds": round(time.monotonic() - started, 2), "isError": reply.get("result", {}).get("isError"), "expect": call.get("expect"), "outcome": verdict, "reply": reply_data(reply) if "result" in reply else reply}, ensure_ascii=False), flush=True)
    unexpected = len(failed) + len(skipped)
    catalog_observation = os.environ.get("PROBE_CATALOG_OBSERVATION")
    if catalog_observation and not unexpected:
        send_call({"name": "context_resolve", "arguments": {"locale": "en"}}, "catalog-observation")
        observed = wait("catalog-observation", deadline)
        data = reply_data(observed)
        catalog_hash = data.get("catalogHash") if isinstance(data, dict) else None
        if outcome(observed) != "ok" or not isinstance(catalog_hash, str) or not re.fullmatch(r"[a-f0-9]{64}", catalog_hash):
            sys.exit("Live gateway did not report a catalog digest")
        Path(catalog_observation).write_text(json.dumps({"catalogHash": catalog_hash}) + "\n", encoding="utf-8")
    retire_child(proc)
    print(json.dumps({"summary": {"calls": len(calls), "passed": passed, "failed": failed, "skipped": skipped, "verdict": "FAIL" if unexpected else "PASS"}}, ensure_ascii=False), flush=True)
    sys.exit(1 if unexpected else 0)


if __name__ == "__main__":
    signal.signal(signal.SIGTERM, interrupted)
    main()
