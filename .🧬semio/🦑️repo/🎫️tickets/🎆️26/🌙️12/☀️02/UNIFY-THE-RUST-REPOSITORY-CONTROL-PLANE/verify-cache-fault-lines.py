"""🩺️ Compare both localized status lines against a real HTTP origin and the message catalogue."""
import http.server
import json
import os
from pathlib import Path
import socket
import subprocess
import sys
import tempfile
import threading

ticket = Path(__file__).resolve().parent
root = Path.cwd()
source = next(root.glob("🧰️framework/*/🦑️repo/*/*/🏗️build/🌐️remote-cache"))
cases = json.loads((source / "📊️status/🧪️tests/🔣️cases.json").read_bytes())["faults"]
stall = json.loads(next((source / "🧪️tests").rglob("📡️wire.json")).read_bytes())["incompleteStatus"]
cases.append({**stall["fault"], "requestStatus": 200, "stall": True})
messages = json.loads((source / "📖️texts/🔣️.json").read_bytes())["messages"]
binary = Path(sys.argv[1]).resolve(strict=True)
authenticated = os.environ.get("SEMIO_PROOF_AUTHENTICATED") == "1"
token = "private-status-test-token"
command = [binary, ticket / "verify-remote-cache-reference.ts"] if binary.name == "bun" else [binary, "remote-cache", "status"]


class Cache(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        if authenticated:
            self.server.observed.append((self.path, self.headers.get("Authorization")))
            if self.headers.get("Authorization") != "Bearer " + token:
                self.send_response(401)
                self.end_headers()
                return
        self.send_response(self.server.code)
        self.end_headers()
        if self.server.stall:
            try:
                self.wfile.write(stall["prefix"].encode())
                self.wfile.flush()
            except (BrokenPipeError, ConnectionResetError):
                return
            self.server.release.wait(10)
        elif self.server.code == 200:
            self.wfile.write(b"malformed")

    def log_message(self, *_):
        pass


with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated") as scratch, http.server.ThreadingHTTPServer(("127.0.0.1", 0), Cache) as httpd, socket.socket() as vacant:
    workspace = Path(scratch)
    (workspace / "🧰️framework").symlink_to(root / "🧰️framework", target_is_directory=True)
    (workspace / "package.json").write_text('{"workspaces":[]}')
    (workspace / "📋️project.json").write_text("{}")
    vacant.bind(("127.0.0.1", 0))
    httpd.release = threading.Event()
    httpd.observed = []
    thread = threading.Thread(target=httpd.serve_forever, daemon=True)
    thread.start()
    try:
        for case in cases:
            httpd.code = case["requestStatus"]
            httpd.stall = case.get("stall", False)
            port = httpd.server_port if httpd.code is not None else vacant.getsockname()[1]
            env = {key: value for key, value in os.environ.items() if not key.startswith(("SEMIO_FLEET_", "SEMIO_REMOTE_CACHE_")) and key not in {"SEMIO_LANGUAGE", "LANGUAGE"}}
            env.update(LANG="C", LC_ALL="C", SEMIO_WORKSPACE_ROOT=str(workspace), REPO_ROOT=str(workspace), SEMIO_REMOTE_CACHE_TEST_SOURCE=str(root), SEMIO_REMOTE_CACHE_ENDPOINT=f"http://127.0.0.1:{port}", SEMIO_REMOTE_CACHE_TIMEOUT_SECONDS="2", SEMIO_FLEET_FETCH="off")
            if authenticated:
                env.update(SEMIO_REMOTE_CACHE_TOKEN=token, SEMIO_REPO_PROFILE="1")
            for lang in (("en", "de") if authenticated else (None,)):
                before = len(httpd.observed)
                result = subprocess.run([*command, "--text", *(["--lang=" + lang] if lang else [])], env=env, cwd=workspace, capture_output=True, text=True, timeout=30, check=True)
                prefix, separator, body = result.stdout.partition("\n{")
                assert separator, result.stdout
                report = json.loads("{" + body)
                assert report["serverFault"]["reason"] == case["reason"]
                assert report["serverFault"]["status"] == case["status"]
                template = messages["status.fault." + case["reason"]]
                expected = [template[language].format(status=httpd.code or 0) for language in ((lang,) if lang else ("en", "de"))]
                assert prefix.splitlines() == expected, (case, prefix, expected)
                if authenticated:
                    assert "cli.native.served" in result.stderr, result.stderr
                    if httpd.code is not None:
                        assert len(httpd.observed) > before and all(value == "Bearer " + token for _, value in httpd.observed[before:]), httpd.observed[before:]
                print(case["reason"], httpd.code, lang or "en/de", "authenticated" if authenticated else "uncredentialed", flush=True)
    finally:
        httpd.release.set()
        httpd.shutdown()
        thread.join()
