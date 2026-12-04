"""🧪 Prepare the real pinned runtime and an authored workspace, then run the requested script."""
from contextlib import ExitStack
from hashlib import sha256
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import platform
import shutil
import signal
import subprocess
import sys
import tempfile
import zipfile
from threading import Event, Thread

ticket = Path(__file__).resolve().parent
checkout = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
generated = ticket / "🗑️generated"
gate = Path(sys.argv[1]).absolute()
origin = sys.argv[2] if len(sys.argv) > 2 else "fleet"
assert origin in ("fleet", "mirror", "upstream")
revision = sys.argv[3] if len(sys.argv) > 3 else None
assert revision in (None, "live-registry", "release-pin", "release-probe", "release-origin", "release-ceiling")
release_pin = revision in ("release-pin", "release-probe", "release-origin", "release-ceiling")
configured_probe = revision in ("release-probe", "release-origin", "release-ceiling")
assert not release_pin or origin == "mirror"
revised_registry = revision is not None
assert not gate.with_name("repo-build").exists()
registry_file = checkout / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json"
registry = json.loads(registry_file.read_bytes())
runtime = registry["runtimes"]["bun"]
machine = json.loads((checkout / ".cache/f/machine.json").read_bytes())
store = os.environ.get("SEMIO_FLEET_STORE_ROOT") or machine["storeRoot"]
target = {"Darwin": "darwin", "Linux": "linux"}[platform.system()]
arch = {"arm64": "arm64", "aarch64": "arm64", "x86_64": "x64"}[platform.machine()]
distribution = next(row for row in runtime["distributions"] if row["platform"] == target
                    and row["arch"] == arch and row["libc"] in ("any", "gnu"))

original_digest = distribution["sha256"]
fixture_archive = Path(store) / "v1/fleet/fetch" / original_digest[:2] / original_digest

class LocalMirror(BaseHTTPRequestHandler):
    requests = []
    started = Event()
    release = Event()

    def log_message(self, *_):
        pass

    def do_GET(self):
        self.requests.append(self.path)
        route = self.path.split("/")[1]
        if route == "mirror":
            self.send_response(302)
            self.send_header("Location", "/blob/" + distribution["archive"])
            self.end_headers()
        elif route == "unsafe":
            self.send_response(302)
            self.send_header("Location", "http://example.invalid/unreachable")
            self.end_headers()
        elif route == "stall":
            self.send_response(200)
            self.send_header("Content-Length", str(distribution["bytes"]))
            self.end_headers()
            self.started.set()
            self.release.wait(5)
        elif route == "corrupt":
            self.send_response(200)
            self.send_header("Content-Length", str(distribution["bytes"]))
            self.end_headers()
            remaining = distribution["bytes"]
            padding = bytes(1 << 20)
            while remaining:
                amount = min(remaining, len(padding))
                self.wfile.write(padding[:amount])
                remaining -= amount
        elif route == "blob":
            self.send_response(200)
            self.send_header("Content-Length", str(distribution["bytes"]))
            self.end_headers()
            with fixture_archive.open("rb") as archive:
                shutil.copyfileobj(archive, self.wfile)
        else:
            self.send_error(404)

def expose_branch(suffix, root, source=checkout):
    destination = root
    for part in suffix.parts[:-1]:
        destination /= part
        source /= part
        destination.mkdir()
        next_branch = suffix.parts[len(destination.relative_to(root).parts)]
        for sibling in source.iterdir():
            if sibling.name != next_branch:
                (destination / sibling.name).symlink_to(sibling, target_is_directory=sibling.is_dir())
    return root / suffix


with ExitStack() as stack:
    root = Path(stack.enter_context(tempfile.TemporaryDirectory(prefix="cold-", dir=generated)))
    if revised_registry:
        if release_pin:
            registry["cache"].update(toolsPartition=[".fixture", "tools"], user=["u"], environment="SEMIO_TEST_RUNTIME_CACHE", mirrorEnvironment="SEMIO_TEST_RUNTIME_MIRROR", runtimeEnvironment="SEMIO_TEST_RUNTIME")
            if revision == "release-ceiling":
                with zipfile.ZipFile(fixture_archive) as pinned:
                    stem = Path(distribution["archive"]).stem
                    member = runtime["download"]["member"].format(stem=stem, executable=runtime["executable"]["unix"])
                    runtime["download"]["maximumExtractedBytes"] = pinned.getinfo(member).file_size
            if revision == "release-origin":
                runtime["download"]["base"] = "https://runtime.example.invalid/releases/bun"
            if configured_probe:
                runtime["probe"]["arguments"] = ["-v"]
            runtime["distributions"] = [distribution]
            repacked = root / "release-pin.zip"
            shutil.copyfile(fixture_archive, repacked)
            with zipfile.ZipFile(repacked, "a") as archive:
                archive.comment += b"independently republished test archive"
            fixture_archive = repacked
            distribution.update(bytes=repacked.stat().st_size, sha256=sha256(repacked.read_bytes()).hexdigest())
            assert distribution["sha256"] != original_digest
        local_registry = expose_branch(registry_file.relative_to(checkout), root)
        registry["messages"]["provisioning"]["en"] += " Fixture registry revision."
        local_registry.write_text(json.dumps(registry, ensure_ascii=False))
    else:
        (root / "🧰️framework").symlink_to(checkout / "🧰️framework", target_is_directory=True)
    (root / "package.json").write_text('{"workspaces":["p/core"]}')
    package = root / "p/core"
    package.mkdir(parents=True)
    (package / "package.json").write_text('{"name":"@native/cold","type":"module","exports":"./index.js"}')
    (package / "index.js").write_text('export const reply = "resolved cold workspace";')
    probe = root / "run.ts"
    probe.write_text('import { reply } from "@native/cold"; console.log(JSON.stringify({reply, args:process.argv.slice(2)}));')
    (root / "📋️project.json").write_text("{}")
    cache = root / "u"
    environment = dict(os.environ, SEMIO_WORKSPACE_ROOT=str(root), REPO_ROOT=str(root),
                       SEMIO_RUNTIME_CACHE=str(cache), SEMIO_FLEET_STORE_ROOT=str(store),
                       SEMIO_LANGUAGE="en", XDG_DATA_HOME=str(root / "empty-stage0"))
    for name in ("SEMIO_MACHINE_STATE_DIRECTORY", "SEMIO_RUNTIME_MIRROR", "SEMIO_FLEET_FETCH", "CARGO_NET_OFFLINE"):
        environment.pop(name, None)
    mirror_variable = registry["cache"]["mirrorEnvironment"]
    if release_pin:
        environment.pop("SEMIO_RUNTIME_CACHE")
        environment["HOME"] = str(root)
        environment["XDG_CACHE_HOME"] = str(root / "xc")
        cache = (root / "Library/Caches" if platform.system() == "Darwin" else root / "xc").joinpath(*registry["cache"]["user"])
        environment[registry["cache"]["runtimeEnvironment"]] = "bun"
        environment["SEMIO_RUNTIME"] = "unused-fixture-runtime"
    if origin != "fleet":
        environment["SEMIO_FLEET_FETCH"] = "off"
    if origin == "mirror":
        server = ThreadingHTTPServer(("127.0.0.1", 0), LocalMirror)
        stack.callback(server.server_close)
        Thread(target=server.serve_forever, daemon=True).start()
        stack.callback(server.shutdown)
        mirror = f"http://127.0.0.1:{server.server_port}"
        environment[mirror_variable] = mirror + "/mirror"
    destination = cache / "bun" / distribution["sha256"]
    executable = destination / "bun"

    expected = {"reply":"resolved cold workspace","args":["two words",""]}
    command = [gate, probe, *expected["args"]]
    if origin == "mirror":
        def refused(route, expected, timeout=15, **overrides):
            env = dict(environment, **{mirror_variable: mirror + "/" + route}, **overrides)
            outcome = subprocess.run(command, env=env, capture_output=True, text=True, timeout=timeout)
            assert outcome.returncode == 2 and expected in outcome.stderr, outcome.stderr
            assert not destination.exists()
            assert not (root / "node_modules").exists()
            assert not list(destination.parent.glob(".lock-*"))
            assert not list(destination.parent.glob(".prepare-*"))

        if revision == "release-origin":
            offline_environment = dict(environment, CARGO_NET_OFFLINE="true")
            offline_environment.pop(mirror_variable)
            origin_failure = subprocess.run(command, env=offline_environment, capture_output=True, text=True, timeout=10)
            assert origin_failure.returncode == 2 and runtime["download"]["base"] + "/" + distribution["archive"] in origin_failure.stderr, origin_failure
            assert not destination.exists() and not LocalMirror.requests
        refused("unsafe", "neither https nor on this machine")
        refused("corrupt", "SHA-256")
        oversized_cache = root / ("x" * 155)
        oversized = oversized_cache / "bun" / distribution["sha256"] / "bun"
        assert len(str(oversized).encode("utf-16-le")) // 2 > registry["cache"]["maximumPathLength"]
        result = subprocess.run(command, env=dict(environment, **{registry["cache"]["environment"]:str(oversized_cache)}), capture_output=True, text=True, timeout=10)
        expected_limit = registry["messages"]["pathTooLong"]["en"].format(path=oversized,limit=registry["cache"]["maximumPathLength"])
        assert result.returncode == 2 and result.stderr.rstrip() == expected_limit and not oversized_cache.exists(), result
        previously = len(LocalMirror.requests)
        refused("mirror", "network access is disabled", CARGO_NET_OFFLINE="true")
        assert len(LocalMirror.requests) == previously
        child = subprocess.Popen(command, env=dict(environment, **{mirror_variable: mirror + "/stall"}),
                                 stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        try:
            assert LocalMirror.started.wait(10)
            child.send_signal(signal.SIGINT)
            _, stderr = child.communicate(timeout=10)
            assert child.returncode == 130 and "Cancelled" in stderr, stderr
            assert not destination.exists()
            assert not list(destination.parent.glob(".lock-*"))
        finally:
            LocalMirror.release.set()
            if child.poll() is None:
                child.kill()
                child.wait()

    if configured_probe:
        runtime["probe"]["arguments"] = ["-e", "console.log('fixture version')"]
        local_registry.write_text(json.dumps(registry, ensure_ascii=False))
        diagnostic = registry["messages"]["probeFailed"]["en"].format(runtime="bun", actual="fixture version", expected=runtime["version"])
        refused("mirror", diagnostic, timeout=120)
        runtime["probe"]["arguments"] = ["-v"]
        local_registry.write_text(json.dumps(registry, ensure_ascii=False))

    first = subprocess.run(command, env=environment, capture_output=True, text=True, timeout=120)
    assert first.returncode == 0, first.stderr
    assert "Provisioning bun " + runtime["version"] in first.stderr, first.stderr
    if revised_registry:
        assert "Fixture registry revision." in first.stderr, first.stderr
    assert json.loads(first.stdout) == expected
    alias = root / "node_modules/@native/cold"
    assert alias.is_symlink() and alias.resolve() == package.resolve()
    captured = json.loads((destination / ".toolchain.json").read_bytes())
    assert captured["archive"] == distribution["sha256"]
    assert captured["executable"] == sha256(executable.read_bytes()).hexdigest()
    assert captured["bytes"] == executable.stat().st_size
    subprocess.run([executable, "--version"], env=environment, check=True, timeout=10)
    if release_pin:
        launch = runtime["launch"]
        original_launch = json.dumps(launch)
        launch["before"] = ["--smol"]
        launch["options"].pop("watch")
        launch["environment"]["SEMIO_FIXTURE_LAUNCH"] = "native configured"
        local_registry.write_text(json.dumps(registry, ensure_ascii=False))
        test_script = root / "launch.ts"
        test_script.write_text("console.log(JSON.stringify([process.env.SEMIO_FIXTURE_LAUNCH,...process.argv.slice(2)]));")
        args = ["a b", ""]
        direct = subprocess.check_output([executable, "--smol", test_script, *args], env=dict(environment, SEMIO_FIXTURE_LAUNCH="native configured"))
        actual = subprocess.run([gate, "--watch", test_script, *args], env=environment, capture_output=True, timeout=10, check=True)
        assert b"[runtime guard] skipped" not in actual.stderr, actual.stderr
        assert actual.stdout == direct and json.loads(actual.stdout) == ["native configured", *args]
        runtime["launch"] = json.loads(original_launch)
        entries = registry["implementation"]["entries"]
        original_entries = json.dumps(entries)
        entries["workspace"] = {"script":"launch.ts","prefix":["one argument",""],"runtime":"bun"}
        local_registry.write_text(json.dumps(registry, ensure_ascii=False))
        workspace_args = ["dev","mcp","stdio","os"]
        reference = subprocess.check_output([executable, test_script, *entries["workspace"]["prefix"], *workspace_args], env=environment)
        assert subprocess.check_output([gate,*workspace_args], env=environment, timeout=10) == reference
        if configured_probe:
            entries["build"] = {"script":"launch.ts","prefix":["custom build"],"runtime":"bun"}
            test_script.write_text("console.log(JSON.stringify([process.env.SEMIO_REPO_BINARY,...process.argv.slice(2)]));")
            local_registry.write_text(json.dumps(registry, ensure_ascii=False))
            for selected in (None, "/explicit repo"):
                child_environment = dict(environment)
                child_environment.pop("SEMIO_REPO_BINARY", None)
                if selected:
                    child_environment["SEMIO_REPO_BINARY"] = selected
                result = subprocess.run([gate,"--repo",root,"run"], env=child_environment, capture_output=True, text=True, timeout=10)
                assert result.returncode == 0, result.stderr
                assert json.loads(result.stdout) == [selected or str(gate.resolve()), "custom build", "run"], result
            entries["build"] = json.loads(original_entries)["build"]
        del entries["workspace"]
        local_registry.write_text(json.dumps(registry, ensure_ascii=False))
        for language in ("en","de"):
            result = subprocess.run([gate,*workspace_args], env=dict(environment, SEMIO_LANGUAGE=language), capture_output=True, text=True, timeout=10)
            expected_error = registry["messages"]["entryUnknown"][language].format(name="workspace",declared=", ".join(sorted(entries)))
            assert result.returncode == 2 and result.stderr.rstrip() == expected_error, result
        registry["implementation"]["entries"] = json.loads(original_entries)
        local_registry.write_text(json.dumps(registry, ensure_ascii=False))
    before = executable.stat().st_mtime_ns
    before_link = alias.lstat().st_ino
    second = subprocess.run(command, env=environment, capture_output=True, text=True, timeout=10)
    assert second.returncode == 0 and "Provisioning bun" not in second.stderr, second.stderr
    assert json.loads(second.stdout) == expected
    if revision == "release-ceiling":
        assert executable.stat().st_size == runtime["download"]["maximumExtractedBytes"]
        runtime["download"]["maximumExtractedBytes"] -= 1
        local_registry.write_text(json.dumps(registry, ensure_ascii=False))
        version = subprocess.run([gate, "--repo", root, "--lang=en", "--version"], env=environment, capture_output=True, text=True, timeout=10)
        assert version.returncode == 0 and str(executable) not in version.stdout, version
        too_large = subprocess.run(command, env=dict(environment, CARGO_NET_OFFLINE="true"), capture_output=True, text=True, timeout=10)
        assert too_large.returncode == 2 and not too_large.stdout, too_large
        runtime["download"]["maximumExtractedBytes"] += 1
        local_registry.write_text(json.dumps(registry, ensure_ascii=False))
    relative_cache = {registry["cache"]["environment"]:os.path.relpath(cache, Path.cwd())}
    relative = subprocess.run(command, env=dict(environment,**relative_cache), capture_output=True, text=True, timeout=10)
    assert relative.returncode == 0 and json.loads(relative.stdout) == expected and not relative.stderr, relative
    assert alias.lstat().st_ino == before_link
    assert executable.stat().st_mtime_ns == before
    assert not list(destination.parent.glob(".prepare-*"))
    if origin == "mirror":
        assert LocalMirror.requests[-2:] == ["/mirror/" + distribution["archive"], "/blob/" + distribution["archive"]]
    case_path = "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime/🧪️tests/launch-error.json"
    failure = json.loads((checkout / case_path).read_bytes())
    tail_case = json.loads((checkout / case_path).with_name("opaque-tail.json").read_bytes())
    raw_tail = [bytes(tail_case["unixBytes"]), *tail_case["following"]]
    executable.write_text("#!" + sys.executable + "\nimport os,sys,json\nprint(json.dumps([os.fsencode(arg).hex() for arg in sys.argv[-3:]]))\n")
    captured.update(bytes=executable.stat().st_size, executable=sha256(executable.read_bytes()).hexdigest())
    (destination / ".toolchain.json").write_text(json.dumps(captured))
    reference = subprocess.check_output([executable, probe, *raw_tail], env=environment)
    public = subprocess.run([gate, probe, *raw_tail], env=environment, capture_output=True, timeout=10)
    assert public.returncode == 0 and public.stdout == reference, public
    raw_path = os.fsencode(root) + b"/" + raw_tail[0] + b".ts"
    if platform.system() == "Linux":
        with open(raw_path, "wb") as file:
            file.write(b"export {};")
    executable.write_text("#!" + sys.executable + "\nimport os,sys,json\nprint(json.dumps([os.fsencode(arg).hex() for arg in sys.argv[1:]]))\n")
    captured.update(bytes=executable.stat().st_size, executable=sha256(executable.read_bytes()).hexdigest())
    (destination / ".toolchain.json").write_text(json.dumps(captured))
    reference = subprocess.check_output([executable, raw_path, *raw_tail], env=environment)
    public = subprocess.run([gate, raw_path, *raw_tail], env=environment, capture_output=True, timeout=10)
    assert public.returncode == 0 and public.stdout == reference, public
    workspace = root / registry["implementation"]["entries"]["workspace"]["script"]
    workspace.write_text("export {};")
    args = ["dev", "mcp", "stdio", "os", *raw_tail]
    reference = subprocess.check_output([executable, workspace, *args], env=environment)
    public = subprocess.run([gate, *args], env=environment, capture_output=True, timeout=10)
    assert public.returncode == 0 and public.stdout == reference, public
    build = registry["implementation"]["entries"]["build"]
    build_script = root / build["script"]
    args = ["exec", "--", *raw_tail]
    reference = subprocess.check_output([executable, build_script, *build["prefix"], *args], env=environment)
    public = subprocess.run([gate, *args], env=environment, capture_output=True, timeout=10)
    assert public.returncode == 0 and public.stdout == reference, public
    executable.write_bytes(("#!/" + failure["program"] + "\n").encode())
    captured.update(bytes=executable.stat().st_size, executable=sha256(executable.read_bytes()).hexdigest())
    (destination / ".toolchain.json").write_text(json.dumps(captured))
    try:
        subprocess.run([executable], check=True)
    except FileNotFoundError:
        pass
    else:
        raise AssertionError("fixture interpreter unexpectedly resolved")
    refused = subprocess.run(command, env=environment, capture_output=True, text=True, timeout=10)
    assert refused.returncode == failure["exitCode"] and not refused.stdout, refused
    assert "Cannot start runtime" in refused.stderr and "Start der Laufzeit fehlgeschlagen" in refused.stderr, refused
    print(f"Verified {origin} preparation, warm reuse and native ownership of a selected runtime launch failure.")
