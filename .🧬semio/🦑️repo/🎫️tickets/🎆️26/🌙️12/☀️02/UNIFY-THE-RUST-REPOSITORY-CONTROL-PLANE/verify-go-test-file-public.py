"""🐹 Compare public runner verdicts with the physical registered Go test process."""

import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import time

root = Path.cwd()
candidate, retained, scratch = map(Path, sys.argv[1:4])
scratch.mkdir(exist_ok=True)
module = scratch / "module"
module.mkdir(exist_ok=True)
(module / "go.mod").write_text("module example.com/owned-test-file\n\ngo 1.21\n")
cases = json.loads((Path(__file__).parent / "go-test-file-vectors.json").read_text())
environment = {**os.environ, "SEMIO_TEST_FILE_OFFLOAD": "never", "SEMIO_REPO_PROFILE": "1",
               "GOWORK": "off", "GOTOOLCHAIN": "local"}
environment.setdefault("SEMIO_SOURCE_SNAPSHOT_MODE", "off")

for case in cases:
    package = module / case["name"]
    package.mkdir(exist_ok=True)
    (package / "verify_test.go").write_text(case["source"])


def run(executable, args, label, extra_environment=None):
    started = time.monotonic()
    result = subprocess.run([executable, "--repo", root, *args], cwd=root, env={**environment, **(extra_environment or {})},
                            capture_output=True, timeout=150)
    (scratch / f"{label}.stdout").write_bytes(result.stdout)
    (scratch / f"{label}.stderr").write_bytes(result.stderr)
    print(json.dumps({"case": label, "ms": round((time.monotonic() - started) * 1000),
                      "exit": result.returncode}), flush=True)
    return result


def verdict(document):
    return {**document, "seconds": None, "files": [
        {key: value for key, value in row.items()
         if key not in ("seconds", "runningMs", "waitedMs", "schedulerWaitedMs", "tail")}
        for row in document["files"]]}


for sample in range(int(os.environ.get("SEMIO_TEST_GO_SAMPLES", "1"))):
    for case in cases:
        name = case["name"]
        path = module / name / "verify_test.go"
        rel = path.relative_to(root).as_posix()
        if sample == 0:
            oracle = run(candidate, ["tools", "exec", "--cwd", module, "go", "--", "test", "./" + name], "go-" + name)
            assert oracle.returncode == case["exit"], oracle.stderr.decode()
            assert case["diagnostic"].encode() in oracle.stdout + oracle.stderr, oracle.stdout
        results = []
        subjects = (("baseline", retained), ("native", candidate))
        for label, executable in subjects[::(-1 if sample % 2 else 1)]:
            result = run(executable, ["test-file", "--lang=" + case["lang"], "--json", "--", rel], f"{label}-{name}-{sample}")
            assert result.returncode == case["exit"], result.stderr.decode()
            assert (b"test-file.native-go.served" in result.stderr) == (label == "native"), result.stderr.decode()
            if label == "native" and os.environ.get("SEMIO_TEST_GO_REQUIRE_DIRECT") == "1":
                assert b"test-file.native-go.direct" in result.stderr, result.stderr.decode()
            reply = json.loads(result.stdout)
            assert reply["status"] == case["status"], reply
            assert reply["files"][0]["mode"] == "go" and reply["files"][0]["file"] == rel, reply
            assert case["diagnostic"].encode() in result.stderr, result.stderr.decode()
            results.append(verdict(reply))
        assert results[0] == results[1], results

failure = module / "fails/verify_test.go"
success = module / "passes/verify_test.go"
result = run(candidate, ["test-file", "--lang=en", "--json", "--bail", "--", failure, success], "native-bail")
assert result.returncode == 1, result.stderr.decode()
assert [item["status"] for item in json.loads(result.stdout)["files"]] == ["failed", "not-run"], result.stdout

xml = scratch / "go-fallback-test.xml"
xml.unlink(missing_ok=True)
result = run(candidate, ["test-file", "--lang=en", "--json", "--", success], "native-report",
             {"SEMIO_TEST_XML_OUTPUT_FILE": str(xml)})
assert result.returncode == 0, result.stderr.decode()
assert b"test-file.native-go.served" not in result.stderr
assert 'name="go test ./passes"' in xml.read_text()

if os.environ.get("SEMIO_TEST_GO_REQUIRE_DIRECT") == "1":
    result = run(candidate, ["capacity", "run", "--memory=1024", "--", candidate,
                             "--repo", root, "test-file", "--lang=en", "--json", "--", success], "native-inherited")
    assert result.returncode == 0, result.stderr.decode()
    assert json.loads(result.stdout)["status"] == "passed"
    assert b"test-file.native-go.served" in result.stderr and b"test-file.native-go.direct" not in result.stderr

if os.name == "posix":
    cancel_package = module / "cancel"
    cancel_package.mkdir(exist_ok=True)
    test = cancel_package / "cancel_test.go"
    test.write_text("""package cancel
import ("os"; "testing"; "strconv"; "time")
func TestWait(t *testing.T) {
   if err := os.WriteFile(os.Getenv("SEMIO_TEST_GO_READY"), []byte(strconv.Itoa(os.Getpid())), 0600); err != nil { t.Fatal(err) }
   time.Sleep(time.Minute)
}
""")
    ready = scratch / "go-test-child.pid"
    ready.unlink(missing_ok=True)
    with (scratch / "native-cancel.stdout").open("wb") as out, (scratch / "native-cancel.stderr").open("wb") as err:
        child = subprocess.Popen([candidate, "--repo", root, "test-file", "--lang=en", "--json", "--", test],
                                 cwd=root, env={**environment, "SEMIO_TEST_GO_READY": str(ready)}, stdout=out, stderr=err)
        try:
            deadline = time.monotonic() + 60
            while not ready.is_file():
                assert child.poll() is None and time.monotonic() < deadline, "Go test did not reach its live body"
                time.sleep(0.05)
            pid = int(ready.read_text())
            child.send_signal(signal.SIGINT)
            assert child.wait(timeout=15) == 130
            for attempt in range(50):
                try:
                    os.kill(pid, 0)
                except ProcessLookupError:
                    break
                time.sleep(0.1)
            else:
                raise AssertionError(f"Retained Go test process {pid}")
        finally:
            if child.poll() is None:
                child.terminate()
                child.wait(timeout=15)
    assert (scratch / "native-cancel.stdout").read_bytes() == b""
    assert b"test-file.native-go.served" in (scratch / "native-cancel.stderr").read_bytes()
    print(json.dumps({"case": "native-cancel", "exit": 130, "goChildReaped": True}), flush=True)
