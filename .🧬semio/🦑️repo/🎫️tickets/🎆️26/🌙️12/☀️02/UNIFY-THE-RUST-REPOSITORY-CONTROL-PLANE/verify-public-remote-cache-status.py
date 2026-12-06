"""🧪️ Compares native public remote-cache status with the retained implementation and an independent HTTP server."""
import datetime
import hashlib
import http.server
import json
import os
from pathlib import Path
import signal
import socket
import subprocess
import sys
import tempfile
import threading
import time

checkout = Path.cwd()
ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
build = checkout / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
fixture = build / "🌐️remote-cache/📊️status/🧪️tests"
native, retained = (Path(arg).resolve() for arg in sys.argv[1:3])
token = "neutral-private-cache-token-123"
cases = json.loads((fixture / "🔣️cases.json").read_bytes())
server_doc = json.loads((fixture / "🔣️server.json").read_bytes())
server_bytes = json.dumps(server_doc, ensure_ascii=False).encode()
status_bounds = json.loads((fixture.parent / "🔣️observation.json").read_bytes())
messages = json.loads((fixture.parents[1] / "📖️texts/🔣️.json").read_bytes())["messages"]


class Server(http.server.ThreadingHTTPServer):
    daemon_threads = True


class Cache(http.server.BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass

    def do_GET(self):
        accepted = self.headers.get("Authorization") == "Bearer " + token
        self.server.observed.append((self.path, accepted))
        if self.server.mode == "slow":
            self.server.waiting.set()
            self.server.release.wait(15)
            return
        if self.server.mode == "parallel" and self.path != "/status":
            with self.server.lock:
                initial = not self.server.first
                self.server.first = True
                if not initial:
                    self.server.concurrent += 1
                    if self.server.concurrent == 3:
                        self.server.overlap.set()
            if not initial and not self.server.overlap.wait(1.0):
                self.send_error(503)
                return
        if not accepted:
            code, payload = 401, b""
        elif self.path == "/status":
            code, payload = (200,server_bytes) if self.server.mode in {200,"parallel"} else (self.server.mode,b"")
        else:
            code, payload = 404, b""
        if self.server.payload is not None and accepted and self.path == "/status":
            payload = self.server.payload
        try:
            self.send_response(code)
            self.send_header("Content-Length", str(len(payload)))
            self.end_headers()
            self.wfile.write(payload)
        except (BrokenPipeError, ConnectionResetError):
            return


def parse(output):
    prefix, marker, document = output.partition("{\n")
    assert marker and output.endswith("\n"), output
    result = json.loads(marker + document)
    for probe in result["probes"] or []:
        assert probe.pop("milliseconds") >= 0
    assert token not in output
    return prefix.splitlines(), result


with tempfile.TemporaryDirectory(prefix="rc-", dir=generated) as scratch:
    root = Path(scratch)
    (root / "🧰️framework").symlink_to(checkout / "🧰️framework", target_is_directory=True)
    (root / "package.json").write_text('{"workspaces":["p/core"]}')
    (root / "📋️project.json").write_text("{}")
    (root / "p/core").mkdir(parents=True)
    (root / "p/core/package.json").write_text('{"name":"@private/cache-status-fixture","type":"module"}')
    directory = root / "store"
    entry = directory / "v1/main/nx/ab/abcdef"
    entry.parent.mkdir(parents=True)
    entry.write_bytes(b"hello")
    (directory / "v1/main/nx/wrong-depth").write_bytes(b"not an entry")
    (entry.parent / "symlink").symlink_to(entry)
    env = {key: value for key, value in os.environ.items()
           if not key.startswith(("SEMIO_REMOTE_CACHE_", "SEMIO_FLEET_", "SEMIO_REPO_PROFILE")) and key not in {"SEMIO_LANGUAGE","LANGUAGE","SEMIO_MACHINE_STATE_DIRECTORY"}}
    env.update(SEMIO_WORKSPACE_ROOT=str(root), REPO_ROOT=str(root), SEMIO_FLEET_FETCH="off",
               SEMIO_REMOTE_CACHE_TEST_SOURCE=str(checkout), SEMIO_RUNTIME_CACHE=str(checkout / ".cache/b/t/m"), LANG="C", LC_ALL="C")
    native_argv = [native, "--repo", root, "remote-cache", "status"]
    retained_argv = [retained, ticket / "verify-remote-cache-reference.ts"]

    def invoke(base, extra=(), environment=env, success=True, profile=False):
        run = subprocess.run([*base, *extra], cwd=root,
                             env=dict(environment, **({"SEMIO_REPO_PROFILE":"json"} if profile else {})),
                             capture_output=True, text=True, timeout=30)
        assert run.returncode == (0 if success else 2), (run.returncode, run.stdout, run.stderr)
        assert token not in run.stdout and token not in run.stderr
        if profile:
            assert "remote_cache_status::try_run" in run.stderr, run.stderr
        return run

    def compare(extra, environment=env):
        before = invoke(retained_argv, extra, environment)
        after = invoke(native_argv, extra, environment, profile=True)
        reference, result = parse(before.stdout), parse(after.stdout)
        assert result == reference, (result, reference)
        return result

    start = time.monotonic()
    with Server(("127.0.0.1", 0), Cache) as httpd:
        httpd.mode, httpd.payload, httpd.observed = 200, None, []
        httpd.waiting, httpd.release = threading.Event(), threading.Event()
        httpd.overlap,httpd.lock,httpd.concurrent = threading.Event(),threading.Lock(),0
        thread = threading.Thread(target=httpd.serve_forever, daemon=True)
        thread.start()
        endpoint = f"http://127.0.0.1:{httpd.server_port}"
        configured = dict(env, SEMIO_REMOTE_CACHE_ENDPOINT=endpoint, SEMIO_REMOTE_CACHE_TOKEN=token,
                          SEMIO_REMOTE_CACHE_ACCESS="read-write", SEMIO_REMOTE_CACHE_TIMEOUT_SECONDS="2")
        try:
            prefix, off = compare(["--directory", "store", "--text"])
            assert not prefix and off["store"]["entries"] == 1 and off["store"]["bytes"] == 5
            assert off["remote"] is None
            for language in ("en", "de"):
                prefix, good = compare(["--directory=store", "--text", "--lang", language], configured)
                assert len(prefix) == 5 and good["effectiveUpload"] and good["remote"]["authorised"]
                assert len(good["probes"]) == len(good["renderings"]) == 3
                assert (good["remote"]["hits"], good["remote"]["misses"]) == (18, 23)
                row = good["divergenceHours"][0]
                hour = datetime.datetime.fromtimestamp(row["hour"]/1000, datetime.timezone.utc).isoformat()[:13] + ":00Z"
                assert row["text"][language] == messages["status.divergences.hour"][language].format(hour=hour,count=3,kinds="rlib 1, stream 2")
            bilingual, _ = compare(["--directory=store","--text"],configured)
            assert len(bilingual)==10 and bilingual[:5]!=bilingual[5:]
            selected = invoke([native, "--repo", root, "--tool", "bazel", "build", "remote-cache", "--workers=off", "status", "--graph-policy", "current"],
                              ["--directory=store", "--text", "--lang=de"], configured, profile=True)
            assert parse(selected.stdout) == (prefix, good)
            httpd.mode="parallel"
            httpd.overlap.clear()
            httpd.concurrent=0
            httpd.first=False
            concurrent=invoke(native_argv,[],configured,profile=True)
            assert httpd.overlap.is_set() and parse(concurrent.stdout)[1]["remote"]["authorised"], (httpd.concurrent, httpd.observed[-5:])
            httpd.mode=200
            assert all(accepted for _,accepted in httpd.observed)
            assert all(path.startswith("/main/") or path == "/status" for path,_ in httpd.observed)
            for case in cases["faults"]:
                code = case["requestStatus"]
                if code is None:
                    continue
                httpd.mode = code
                httpd.payload = b"broken json" if code == 200 else None
                lines, fault = compare(["--text"],configured)
                expected = messages["status.fault." + case["reason"]]
                assert lines == [expected[language].format(status=code) for language in ("en", "de")]
                assert fault["server"] is None
                assert fault["serverFault"]["reason"] == case["reason"]
                assert fault["serverFault"]["status"] == case["status"]
            with socket.socket() as vacant:
                vacant.bind(("127.0.0.1", 0))
                gone = f"http://127.0.0.1:{vacant.getsockname()[1]}"
                lines, unreachable = compare(["--text"],dict(configured, SEMIO_REMOTE_CACHE_ENDPOINT=gone))
                assert lines == [messages["status.fault.unreachable"][language] for language in ("en", "de")]
                assert unreachable["serverFault"]["reason"] == "unreachable"
                assert not unreachable["remote"]["reachable"]
            httpd.mode = 200
            httpd.payload = b" " * (status_bounds["maximumServerBytes"] + 1)
            _, oversized = compare([], configured)
            assert oversized["serverFault"]["reason"] == "malformed"
            httpd.payload = None
            _, unauthorized = compare([],dict(configured, SEMIO_REMOTE_CACHE_TOKEN="wrong-token"))
            assert not unauthorized["remote"]["authorised"] and unauthorized["serverFault"]["status"] == 401
            unknown = ["--directory", "--text"]
            old = invoke(retained_argv, unknown, configured, success=False)
            new = invoke(native_argv, unknown, configured, success=False)
            assert old.stderr.strip() == new.stderr.strip() and not new.stdout
            if os.name == "posix":
                httpd.mode = "slow"
                proc = subprocess.Popen(native_argv, cwd=root, env=configured, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
                try:
                    assert httpd.waiting.wait(8), "transport never started"
                    time.sleep(1.2)
                    proc.send_signal(signal.SIGINT)
                    out, err = proc.communicate(timeout=6)
                    assert proc.returncode == 130 and not out, (proc.returncode, out, err)
                    assert any(word in err.decode() for word in ("Checking the remote-cache endpoint", "Remote-Cache-Endpunkt")), err
                finally:
                    httpd.release.set()
                    if proc.poll() is None:
                        proc.kill()
                        proc.communicate()
        finally:
            httpd.shutdown()
            thread.join()
    if os.name == "posix":
        store=root/"fleet"
        facts=store/"v1/fleet/cache.json"
        facts.parent.mkdir(parents=True)
        os.mkfifo(facts)
        machine=root/".cache/f/machine.json"
        machine.parent.mkdir(parents=True,exist_ok=True)
        machine.write_text(json.dumps({"storeRoot":str(store)}))
        started=time.monotonic()
        stalled=invoke(native_argv,["--directory=store"],env,profile=True)
        _, document=parse(stalled.stdout)
        assert not document["configured"] and document["store"]["entries"] == 1
        assert time.monotonic()-started < 4.0, stalled.stderr
        facts.unlink()
        registration=store/"v1/origins/isolated-test-origin/fleet-auth.json"
        registration.parent.mkdir(parents=True)
        os.mkfifo(registration)
        machine.write_text(json.dumps({"storeRoot":str(store),"originId":"isolated-test-origin","groupId":"isolated-fleet"}))
        registration_stalled=invoke(native_argv,[],env,profile=True)
        _, registration_document=parse(registration_stalled.stdout)
        assert not registration_document["configured"] and registration.is_fifo()
        registration.unlink()
        invoke(native_argv,[],env,profile=True)
        assert json.loads(registration.read_text())["originId"] == "isolated-test-origin"

    assert entry.read_bytes() == b"hello"
    print(json.dumps({"result":"passed","native":hashlib.sha256(native.read_bytes()).hexdigest(),
                      "seconds":round(time.monotonic()-start,3),"fixture":"private loopback plus retained TS"}))
