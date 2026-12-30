"""End-to-end check of the gateway's device test server with curl. Usage: gateway-device-check.py <device executable> <scratch folder>"""
import base64, json, os, pathlib, signal, socket, subprocess, sys, time

binary, scratch = sys.argv[1], pathlib.Path(sys.argv[2])
port = 7821
with socket.socket() as probe:
    assert probe.connect_ex(("127.0.0.1", port)) != 0, "port 7821 is taken"
server = subprocess.Popen([binary], env={**os.environ, "SEMIO_DEVICE_PORT": str(port), "SEMIO_DEVICE_MINUTES": "4"}, stdout=subprocess.PIPE, text=True)
configs, failures = {}, []

def check(label, condition, detail=""):
    print(("ok   " if condition else "FAIL ") + label + ("" if condition else f": {detail}"[:600]))
    if not condition:
        failures.append(label)

def curl(path, role="owner", body=None, seconds=20):
    command = ["curl", "-sS", "--max-time", str(seconds), "-w", "\n%{http_code}"]
    if role:
        command += ["-K", str(configs[role])]
    if body is not None:
        command += ["-H", "Content-Type: application/json", "--data-binary", json.dumps(body)]
    done = subprocess.run(command + [f"http://127.0.0.1:{port}/api/{path}"], capture_output=True, text=True)
    text, _, status = done.stdout.rpartition("\n")
    return int(status or 0), text

def call(path, role="owner", body=None):
    status, text = curl(path, role, body)
    try:
        return status, json.loads(text)
    except ValueError:
        return status, {"raw": text}

def until(label, probe, seconds=30):
    deadline = time.time() + seconds
    while time.time() < deadline:
        value = probe()
        if value:
            return value
        time.sleep(0.2)
    check(label, False, "timed out")
    return None

def lines(text):
    return [json.loads(line) for line in text.splitlines() if line.strip()]

def output(session):
    _, text = curl(f"tasks/output?id={session}", seconds=3)
    events = lines(text)
    return events, b"".join(base64.b64decode(event["data"]) for event in events if event["type"] == "output")

def task(session):
    return next((task for task in call("tasks")[1]["tasks"] if task["id"] == session), None)

def start(command, extra=None):
    status, body = call("commands/start", body={"id": command, "language": "en", **(extra or {})})
    check(f"start {command}", status == 200, (status, body))
    return body["tasks"][0]

try:
    access_file = pathlib.Path(server.stdout.readline().strip())
    folder = access_file.parent
    check("access file is owner-only", access_file.stat().st_mode & 0o777 == 0o600)
    access = json.loads(access_file.read_text())
    for role in ["owner", "operator", "viewer"]:
        configs[role] = scratch / f"curl-{role}.conf"
        with os.fdopen(os.open(configs[role], os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600), "w") as handle:
            handle.write(f'header = "Authorization: Bearer {access[role]}"\n')

    check("no token is 401", curl("tasks", role=None)[0] == 401)
    for role in ["owner", "operator"]:
        status, body = call("tasks", role)
        check(f"{role} reads tasks with a daemon", status == 200 and body["daemon"] and body["server"]["protocol"], (status, body))
    for path in ["tasks", "commands?language=en", "files", "files/document?path=samples/notes.md", "plane", "preferences"]:
        status, body = call(path, "viewer")
        check(f"viewer is refused {path}", status == 403 and body["code"] == "forbidden", (status, body))
    check("viewer cannot post", call("daemon", "viewer", {"action": "shutdown"})[0] == 403)

    commands = until("discovery completes", lambda: (lambda page: page if page["complete"] else None)(call("commands?language=en")[1]))
    listed = {command["id"] for command in commands["commands"]}
    check("declared commands are listed", {"tool:device/colour", "tool:device/echo", "tool:device/fail", "repo:ticket.open"} <= listed, sorted(listed)[:20])

    colour = start("tool:device/colour")
    until("colour exits", lambda: (task(colour["id"]) or {}).get("status") == "exited")
    events, data = output(colour["id"])
    check("output stream replays colours and ends", events[0]["type"] == "replay" and b"\x1b[32mgreen" in data and events[-1]["type"] == "end", (events[:2], data))

    echo = start("tool:device/echo")
    ready = until("echo reports ready", lambda: (task(echo["id"]) or {}).get("readyUrl"))
    check("ready URL is local", bool(ready) and ready.startswith("http://127.0.0.1:"), ready)
    status, body = call("tasks/input", "operator", {"id": echo["id"], "incarnation": echo["incarnation"], "data": base64.b64encode(b"hello\r").decode()})
    check("operator sends input", status == 200, (status, body))
    events, data = output(echo["id"])
    check("live stream shows the echo", b"got:hello" in data and any(event["type"] == "live" for event in events) and events[-1]["type"] != "end", data)
    status, body = call("tasks/action", body={"id": echo["id"], "incarnation": "instance-0-0-0", "action": "stop"})
    check("stale incarnation is 409", status == 409 and body["code"] == "stale_task", (status, body))
    status, body = call("tasks/action", body={"id": echo["id"], "incarnation": echo["incarnation"], "action": "stop"})
    check("echo stops", status == 200 and body["task"]["status"] not in ("running", "stopping", "pending"), (status, body))

    failing = start("tool:device/fail")
    until("fail ends", lambda: (task(failing["id"]) or {}).get("status") == "exited")
    check("failure keeps its exit code", task(failing["id"])["code"] == 3, task(failing["id"]))

    status, document = call("files/document?path=samples/notes.md")
    check("document loads", status == 200, (status, document))
    save = {"path": "samples/notes.md", "revision": document["revision"], "text": "# Changed\n"}
    check("save succeeds", call("files/save", body=save)[0] == 200)
    status, body = call("files/save", body={**save, "text": "# Stale\n"})
    check("stale save is a conflict", status == 409 and body["code"] == "conflict", (status, body))
    check("the file kept the first save", (folder / "workspace/samples/notes.md").read_text() == "# Changed\n")
    for role, code in [("owner", "protected"), ("operator", "protected"), ("viewer", "forbidden")]:
        for path in ["files/document?path=.env", "files/document?path=%2Eenv", "files/entry?path=.ENV"]:
            status, text = curl(path, role)
            check(f"{role} is refused {path}", status == 403 and code in text and "dummy-value" not in text, (status, text))
        status, text = curl("files/save", role, {"path": ".env", "revision": "r1", "text": "x"})
        check(f"{role} cannot save .env", status == 403, (status, text))
    check("listing hides .env", ".env" not in curl("files")[1])
    status, text = curl(f"files/document?path={access_file}")
    check("the token file is out of reach", status == 400 and access["owner"] not in text, status)
    status, body = call("files/document?path=samples/big.txt")
    check("900 KB text loads", status == 200 and len(body["text"]) > 900_000, status)
    status, body = call("files/document?path=samples/binary.bin")
    check("binary is not text", status == 400 and body["code"] == "not_text", (status, body))

    status, body = call("commands/preview", body={"id": "repo:ticket.open", "language": "en", "parameters": {"title": "Sample", "goal": "SAMPLE-GOAL", "prompt": "Sample", "client": "codex"}})
    check("ticket.open previews as mutating", status == 200 and body["mutating"], (status, body))
    ticket = {"parameters": {"title": "Sample", "goal": "SAMPLE-GOAL", "prompt": "Sample", "client": "codex"}}
    status, body = call("commands/start", body={"id": "repo:ticket.open", "language": "en", **ticket})
    check("ticket.open needs confirmation", status == 409 and body["code"] == "confirmation_required", (status, body))
    before = sorted(map(str, (folder / "workspace").rglob("*ticket.json")))
    opened = start("repo:ticket.open", {**ticket, "confirmed": True})
    until("confirmed ticket.open ends", lambda: (task(opened["id"]) or {}).get("status") == "exited")
    check("it ends with a failure code", task(opened["id"])["code"] == 1, task(opened["id"]))
    check("it is preview only", b"preview only" in output(opened["id"])[1])
    check("it wrote no ticket", before == sorted(map(str, (folder / "workspace").rglob("*ticket.json"))))

    status, plane = call("plane")
    check("plane has goals, tickets and a conflict", status == 200 and plane["goals"] and len(plane["tickets"]) == 2 and plane["conflicts"] and plane["agents"], (status, plane))
    status, body = call("preferences")
    check("preferences show the furnished values", status == 200 and body["appearance"] == "dark" and body["layout"] == "rows", (status, body))
    status, body = call("fleet?range=1h&language=en")
    check("fleet answers", status == 200 and "rows" in body, (status, body))
    _, text = curl("tasks/watch", seconds=2)
    check("watch begins with the full state", lines(text)[0]["type"] == "tasks", text[:200])

    echo = start("tool:device/echo")
    server.send_signal(signal.SIGINT)
    check("server exits cleanly", server.wait(timeout=30) == 0, server.returncode)
    check("temporary folder is removed", not folder.exists(), folder)
    survivors = lambda: subprocess.run(["pgrep", "-f", pathlib.Path(binary).name], capture_output=True, text=True).stdout.split()
    survivors = [pid for pid in survivors() if int(pid) != os.getpid() and "gateway-device-check" not in subprocess.run(["ps", "-o", "command=", "-p", pid], capture_output=True, text=True).stdout]
    check("no daemon is left", not survivors, survivors)
    check("no task is left", not echo.get("pid") or subprocess.run(["ps", "-p", str(echo["pid"])], capture_output=True).returncode != 0, echo.get("pid"))
finally:
    if server.poll() is None:
        server.send_signal(signal.SIGINT)
        server.wait(timeout=30)
    for config in configs.values():
        config.unlink(missing_ok=True)
print(f"{len(failures)} failures")
sys.exit(bool(failures))
