"""Exercise native serve status and list against a physical local journal."""

import json
import os
import queue
import signal
from pathlib import Path
import subprocess
import sys
import tempfile
import threading
import time

MODULE = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve")



def diagnostics(stderr, profiled):
    lines = stderr.splitlines()
    rows = {line for line in lines if len(line.split("\t")) == 7 and line.split("\t", 1)[0].isdigit()}
    markers = {row.split("\t")[2] for row in rows}
    assert not {"door.runtime", "spawn.bun"}.intersection(markers), markers
    if profiled:
        assert "cli.native.served" in markers, stderr
    headers = ("#repo-profile\t", "#seq\t", "#total\t")
    return [line for line in lines if line not in rows and not line.startswith(headers)]


def verify_wait(root, binary, env, messages, fixture, profiled):
    document = json.loads((MODULE / "🧪️tests/🧫️fixtures/wait.json").read_bytes())
    for case in document["cases"]:
        name = case["name"]
        if case.get("interrupt") and os.name == "nt":
            continue
        path = root / ".cache/f/serve" / name
        path.mkdir()
        journal = path / "events.jsonl"
        now = time.time_ns() // 1_000_000
        def events(kinds):
            rows = []
            for kind in kinds:
                row = {"kind": kind, "atMs": now}
                if kind == "started":
                    row.update(name=name, argv=[], supervisorPid=os.getpid(), logFile=str(path / "output.log"))
                if kind == "ready":
                    row["url"] = fixture["expect"]["url"]
                if kind == "failed":
                    row["reason"] = "exited"
                if kind == "exited":
                    row["code"] = 0
                rows.append(json.dumps(row) + "\n")
            return "".join(rows)
        if not case.get("noJournal"):
            journal.write_text(events(["started", *case.get("journal", [])]), encoding="utf-8")
            (path / "heartbeat").write_text(str(now), encoding="utf-8")

        def command(language="en", json_output=True):
            flags = ["--json"] if json_output else []
            limit = str(case.get("timeout", 3))
            return [str(binary), f"--repo={root}", "serve", "wait", name, "--timeout", limit, f"--language={language}", *flags]

        first = ""
        with subprocess.Popen(command(), stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, env=env) as child:
            if case.get("afterProgress") or case.get("interrupt"):
                lines = queue.Queue()
                reader = threading.Thread(target=lambda: lines.put(child.stderr.readline()), daemon=True)
                reader.start()
                try:
                    first = lines.get(timeout=5)
                    reader.join(timeout=5)
                    assert first == f"{name}: starting\n", first
                    if case.get("interrupt"):
                        child.send_signal(signal.SIGINT)
                    else:
                        with journal.open("a", encoding="utf-8") as file:
                            file.write(events(case["afterProgress"]))
                except BaseException:
                    child.kill()
                    raise
            before = {item.name: item.read_bytes() for item in path.iterdir()}
            try:
                stdout, stderr = child.communicate(timeout=10)
            except subprocess.TimeoutExpired:
                child.kill()
                raise
            assert child.returncode == case["exit"], (name, child.returncode, stdout, stderr)
        assert before == {item.name: item.read_bytes() for item in path.iterdir()}
        actual = diagnostics(first + stderr, profiled)
        expected = [f"{name}: {phase}" for phase in case["progress"]]
        assert actual == expected, (name, actual, expected, stderr)
        if case.get("interrupt"):
            assert stdout == ""
            continue
        result = json.loads(stdout)
        if "phase" in case:
            assert (result["name"], result["phase"]) == (name, case["phase"])
        else:
            assert result == {"timeout": True}
        assert result.get("timeout", False) == ("timeout" in case)
        if case.get("phase") == "ready":
            assert result["url"] == fixture["expect"]["url"]
        if name == "timeout":
            german = subprocess.run(command("de", False), env=env, capture_output=True, text=True, timeout=10)
            expected = messages["wait.timeout"]["de"].format(name=name, seconds=case["timeout"], phase=case["phase"])
            assert german.returncode == case["exit"] and german.stdout.strip() == expected
            diagnostics(german.stderr, profiled)
    unknown = subprocess.run([str(binary), f"--repo={root}", "serve", "wait", "missing", "--language=en"],
                             capture_output=True, env=env, text=True, timeout=10)
    assert unknown.returncode == 1 and unknown.stdout == ""
    assert diagnostics(unknown.stderr, profiled) == [messages["unknown"]["en"].format(name="missing")]



def verify_logs(root, binary, env, messages, profiled):
    cases = json.loads((MODULE / "🧪️tests/🧫️fixtures/logs.json").read_bytes())
    def start(name, content):
        directory = root / ".cache/f/serve" / name
        directory.mkdir()
        log = directory / "output.log"
        now = time.time_ns() // 1_000_000
        row = dict(kind="started", atMs=now, name=name, argv=["repo"], supervisorPid=os.getpid(), logFile=str(log))
        journal = directory / "events.jsonl"
        journal.write_text(json.dumps(row) + "\n", encoding="utf-8")
        (directory / "heartbeat").write_text(str(now), encoding="utf-8")
        if content is not None:
            log.write_bytes(content.encode())
        argv = [str(binary), f"--repo={root}", "serve", "logs", name, "--language=en"]
        return argv, log, journal

    argv, log, _ = start("tail-fixture", cases["initial"])
    for case in cases["tail"]:
        result = subprocess.run([*argv, f"--tail={case['count']}"], capture_output=True, timeout=10, env=env)
        assert result.returncode == 0 and result.stdout == case["output"].encode(), result
        assert diagnostics(result.stderr.decode(), profiled) == []
    assert log.read_bytes() == cases["initial"].encode()
    argv, _, _ = start("missing-log-fixture", None)
    result = subprocess.run(argv, capture_output=True, timeout=10, env=env)
    assert result.returncode == 1
    assert result.stdout.decode().strip() == messages["log.missing"]["en"].format(name="missing-log-fixture")
    diagnostics(result.stderr.decode(), profiled)

    def follow(name, interrupt=False):
        case = cases["follow"]
        argv, log, journal = start(name, case["initial"])
        with subprocess.Popen([*argv, "--follow"], stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env) as child:
            lines = queue.Queue()
            reader = threading.Thread(target=lambda: lines.put(child.stdout.readline()), daemon=True)
            reader.start()
            try:
                first = lines.get(timeout=5)
                reader.join(timeout=5)
                assert first == case["initial"].encode(), first
                if interrupt:
                    child.send_signal(signal.SIGINT)
                else:
                    for part in case["chunks"]:
                        with log.open("ab") as file:
                            file.write(bytes(part))
                        time.sleep(0.35)
                    with journal.open("a", encoding="utf-8") as file:
                        file.write(json.dumps(dict(kind="failed", atMs=time.time_ns() // 1_000_000, reason="exited")) + "\n")
                stdout, stderr = child.communicate(timeout=10)
            except BaseException:
                child.kill()
                raise
            assert child.returncode == 0, (stdout, stderr)
        assert first + stdout == case["initial" if interrupt else "output"].encode(), (first, stdout, stderr)
        assert diagnostics(stderr.decode(), profiled) == []
    follow("follow-fixture")
    if os.name != "nt":
        follow("follow-cancel-fixture", interrupt=True)



def main():
    binary = Path(sys.argv[1]).resolve(strict=True)
    ticket = Path(__file__).parent
    with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated", prefix="serve-status-") as directory:
        root = Path(directory).resolve()
        (root / "📋️project.json").write_text("{}", encoding="utf-8")
        (root / "package.json").write_text('{"workspaces":[]}', encoding="utf-8")
        messages = json.loads((MODULE / "🧬️schema/🔣️.json").read_bytes())["definitions"]["Messages"]["const"]["messages"]
        fixture = json.loads((MODULE / "🧪️tests/🧫️fixtures/journal-read.json").read_bytes())
        now = time.time_ns() // 1_000_000
        for name in ("beta", "alpha"):
            source = root / ".cache" / "f" / "serve" / name
            source.mkdir(parents=True)
            log = source / "output.log"
            log.write_bytes(fixture["log"].encode())
            events = fixture["journal"]
            def line(event):
                if isinstance(event, str):
                    return event
                mapped = dict(event, atMs=event["atMs"] + now - fixture["nowMs"])
                if mapped["kind"] == "started":
                    mapped.update(name=name, logFile=str(log), supervisorPid=os.getpid())
                return json.dumps(mapped)
            if name == "beta":
                events = [*events, {"kind": "failed", "atMs": fixture["nowMs"], "reason": "exited"}]
            (source / "events.jsonl").write_text("\n".join(map(line, events)) + "\n", encoding="utf-8")
            (source / "heartbeat").write_text(str(now), encoding="utf-8")
        env = dict(os.environ)
        for name in ("SEMIO_MACHINE_STATE_DIRECTORY", "SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT"):
            env.pop(name, None)
        fixture_probe = "--fixture-probe" in sys.argv[2:]
        if not fixture_probe:
            env["SEMIO_REPO_PROFILE"] = "1"
        def run(*args, expected=0, language="en"):
            result = subprocess.run(
                [str(binary), f"--repo={root}", "serve", *args, f"--language={language}"],
                capture_output=True, encoding="utf-8", timeout=15, env=env,
            )
            assert result.returncode == expected, (result.returncode, result.stdout, result.stderr)
            diagnostics(result.stderr, not fixture_probe)
            return result.stdout
        expected = json.loads(run("list", "--json"))
        assert expected["version"] == 1
        assert [(row["name"], row["phase"]) for row in expected["serves"]] == [("alpha", "ready"), ("beta", "failed")]
        assert json.loads(run("status", "--json")) == expected
        assert json.loads(run("status", "alpha", "--json")) == expected["serves"][0]
        assert json.loads(run("status", "beta", "--json", expected=1)) == expected["serves"][1]
        assert expected["serves"][0]["logBytes"] == fixture["expect"]["logBytes"]
        for language in ("en", "de"):
            expected_text = messages["phase.ready"][language].replace("{name}", "alpha").replace("{url}", fixture["expect"]["url"])
            assert run("status", "alpha", language=language).strip() == expected_text
        prefix = subprocess.run(
            [str(binary), f"--repo={root}", "--language=en", "serve", "status", "alpha", "--json"],
            capture_output=True, encoding="utf-8", timeout=15, env=env, check=True,
        )
        assert json.loads(prefix.stdout) == expected["serves"][0]
        diagnostics(prefix.stderr, not fixture_probe)
        if fixture_probe:
            run("status", "unknown", expected=99)
            run("stop", "alpha", expected=99)
        verify_wait(root, binary, env, messages, fixture, not fixture_probe)
        verify_logs(root, binary, env, messages, not fixture_probe)
    print("Native serve list, status, wait and logs passed.")


if __name__ == "__main__":
    main()
