from argparse import ArgumentParser
from hashlib import file_digest, sha256
from json import dumps, loads
from os import environ, name as os_name
from pathlib import Path
from queue import Empty, Queue
from shutil import copy2
from signal import SIGTERM
from sys import argv
from statistics import median
from subprocess import DEVNULL, PIPE, Popen, TimeoutExpired, run
from tempfile import TemporaryDirectory
from threading import Thread
from time import monotonic, perf_counter_ns


def sha(path):
    with path.open("rb") as stream:
        return file_digest(stream, "sha256").hexdigest()


def seed(base, executable, frontend, publish, release):
    entry = base / ".local/bin/repo"
    root = base / ".local/share/semio/repo"
    entry.parent.mkdir(parents=True)
    root.mkdir(parents=True)
    copy2(executable, entry)
    selected = run([publish, root, frontend, sha(frontend), release],
                   capture_output=True, check=True, text=True).stdout.strip()
    (root / "dispatch-native.json").write_text(dumps({
        "version": 1, "generation": selected, "digest": sha(entry)
    }) + "\n")
    return entry, root / "g" / selected / "repo", root


def invocation(binary, command, env, cwd):
    start = perf_counter_ns()
    result = run([binary, command], env=env, cwd=cwd, capture_output=True, timeout=10)
    return (perf_counter_ns() - start) / 1e6, (result.returncode, result.stdout, result.stderr)


def mcp(program, env):
    with Popen([program, "mcp"], env=env, stdin=PIPE, stdout=PIPE,
               stderr=DEVNULL, text=True) as peer:
        lines = Queue()
        def receive():
            try:
                for line in peer.stdout:
                    lines.put(line)
            finally:
                lines.put(None)

        Thread(target=receive, daemon=True).start()

        def request(message, identity=None):
            peer.stdin.write(dumps({"jsonrpc": "2.0", **message}) + "\n")
            peer.stdin.flush()
            if identity is None:
                return None
            try:
                deadline = monotonic() + 15
                while monotonic() < deadline:
                    line = lines.get(timeout=max(0, deadline - monotonic()))
                    if line is None:
                        raise RuntimeError(f"MCP closed before reply to request {identity}")
                    reply = loads(line)
                    if reply.get("id") == identity:
                        return reply["result"], line
                raise Empty
            except Empty:
                raise RuntimeError(f"No MCP reply to request {identity}") from None

        try:
            hello = request({"id": 1, "method": "initialize", "params": {
                "protocolVersion": "2025-06-18", "capabilities": {},
                "clientInfo": {"name": "dispatcher-qualification", "version": "1"}
            }}, 1)
            request({"method": "notifications/initialized"})
            catalog = request({"id": 2, "method": "tools/list", "params": {}}, 2)
            return hello, catalog
        finally:
            peer.stdin.close()
            try:
                peer.wait(timeout=5)
            except TimeoutExpired:
                peer.terminate()
                peer.wait(timeout=5)


def verify_process(dispatcher, root, publish, fake, env):
    run([publish, root, fake, sha(fake), "-"], check=True, capture_output=True)
    env = {**env, "SEMIO_REPO_MCP_CLIENT": "codex"}
    raw = [b"", b"two words", b"x\xff", b"--"]
    result = run([dispatcher, b"record", *raw], env=env, capture_output=True, timeout=10)
    assert result.returncode == 37 and result.stderr == b""
    assert result.stdout.splitlines() == [b"codex", *(arg.hex().encode() for arg in raw)]
    with Popen([dispatcher, "wait"], env=env, stdout=PIPE) as child:
        ready = Queue()
        Thread(target=lambda: ready.put(child.stdout.readline()), daemon=True).start()
        try:
            assert ready.get(timeout=10) == f"ready {child.pid}\n".encode()
            child.terminate()
            assert child.wait(timeout=10) == -SIGTERM
        finally:
            if child.poll() is None:
                child.kill()


def verify_trace(thin, direct, env, cwd, scratch):
    modules = cwd / "🧰️framework/🛍️products/🦑️repo/🔨️modules"
    fixture = modules / "⌨️cli/🧪️tests/🧫️fixtures/🚪️entrypoint/dispatcher-trace.json"
    contract = loads(fixture.read_text())
    _, direct_help = invocation(direct, contract["argument"], env, cwd)
    _, traced = invocation(thin, contract["argument"], {**env, "SEMIO_REPO_PROFILE": "json"}, cwd)
    assert traced[:2] == direct_help[:2], traced
    stdout_trace = scratch / "dispatcher-trace.jsonl"
    stdout_trace.write_bytes(traced[2])
    schema = modules / "📚️library/🏗️build/⏱️profile/🧬️schema/🔣️.json"
    oracle = """
import Ajv from 'ajv'; import {readFileSync as read} from 'node:fs';
const fixture=JSON.parse(read(process.env.SEMIO_FIXTURE));
const schema=JSON.parse(read(process.env.SEMIO_PROFILE_SCHEMA));
const reports=read(process.env.SEMIO_DISPATCHER_TRACE,"utf8").trimEnd().split(String.fromCharCode(10)).map(line=>JSON.parse(line));
const validates=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/Profile"});
if(reports.length!==2 || reports.some(row=>!validates(row)))throw Error(JSON.stringify(validates.errors));
const [launcher,frontend]=reports,contains=(report,phases)=>phases.every(phase=>report.rows.some(row=>row.phase===phase));
if(!contains(launcher,fixture.launcher)||!contains(frontend,fixture.frontend)||frontend.timeOrigin<=launcher.timeOrigin||
   (process.env.SEMIO_SAME_PID==="1"&&launcher.pid!==frontend.pid))throw Error(JSON.stringify(reports));
console.log(JSON.stringify({launcher:launcher.rows,frontend:frontend.rows,transitionMs:frontend.timeOrigin-launcher.timeOrigin-launcher.total}));
"""
    run(["repo", "tools", "exec", "--light", "bun", "--", "-e", oracle], check=True,
        env={**env, "SEMIO_FIXTURE": str(fixture), "SEMIO_PROFILE_SCHEMA": str(schema),
             "SEMIO_DISPATCHER_TRACE": str(stdout_trace), "SEMIO_SAME_PID": "1" if os_name == "posix" else "0"})


def measure_installed_help(thin, direct, env, cwd):
    routes = {"dispatcher": thin, "immutable": direct}
    samples = {route: [] for route in routes}
    expected = invocation(direct, "--help", env, cwd)[1]
    assert expected[0] == 0 and expected[1]
    for trial in range(15):
        order = routes if trial % 2 == 0 else reversed(routes)
        for route in order:
            elapsed, output = invocation(routes[route], "--help", env, cwd)
            assert output == expected
            samples[route].append(elapsed)
    print(dumps({"kind": "semio-installed-help-benchmark", "trials": 15,
                 "warmMedianMs": {route: round(median(times), 3) for route, times in samples.items()},
                 "helpDigest": sha256(expected[1]).hexdigest()}), flush=True)


def main():
    if len(argv) > 1 and argv[1] == "--installed-trace":
        parser = ArgumentParser()
        parser.add_argument("--installed-trace", nargs=3, metavar=("DISPATCHER", "FRONTEND", "SCRATCH"),
                            type=lambda value: Path(value).resolve(strict=True), required=True)
        args = parser.parse_args()
        thin, direct, scratch = args.installed_trace
        generated = Path(__file__).resolve().parent / "🗑️generated"
        if not scratch.is_dir() or not scratch.is_relative_to(generated):
            parser.error("Use a scratch directory inside the ticket generated root")
        for key in ("SEMIO_MCP_FRONT", "SEMIO_REPO_MCP_CLIENT", "SEMIO_REPO_PROFILE"):
            environ.pop(key, None)
        env, cwd = dict(environ), Path.cwd()
        verify_trace(thin, direct, env, cwd, scratch)
        measure_installed_help(thin, direct, env, cwd)
        return
    parser = ArgumentParser()
    for arg in ("thin", "stable", "frontend", "publish", "fake"):
        parser.add_argument(arg, type=lambda s: Path(s).resolve())
    parser.add_argument("--trials", type=int, default=30)
    parser.add_argument("--trace", action="store_true")
    args = parser.parse_args()
    env = {**environ, "SEMIO_LANGUAGE": "en"}
    for key in ("SEMIO_MCP_FRONT", "SEMIO_REPO_MCP_CLIENT", "SEMIO_REPO_PROFILE"):
        env.pop(key, None)
    generated = Path(__file__).parent / "🗑️generated"
    release = sha(args.frontend.with_name("release-source.json"))
    with TemporaryDirectory(prefix="q", dir=generated) as path:
        base = Path(path).resolve()
        thin, direct, root = seed(base / "a", args.thin, args.frontend, args.publish, release)
        full, _, _ = seed(base / "b", args.stable, args.frontend, args.publish, release)
        binaries = {"stable": full, "thin": thin, "direct": direct}
        print("size", {key: value.stat().st_size for key, value in binaries.items()}, flush=True)
        checkout = Path.cwd()
        if args.trace:
            verify_trace(thin, direct, env, checkout, base)
        for option, cwd in (("--version", checkout), ("--help", checkout), ("--version", checkout.anchor)):
            initial = {key: invocation(value, option, env, cwd) for key, value in binaries.items()}
            expected = initial["direct"][1]
            assert expected[0] == 0 and expected[1]
            assert all(item[1] == expected for item in initial.values()), initial
            samples = {key: [] for key in binaries}
            for repeat in range(args.trials):
                order = list(binaries) if repeat % 2 == 0 else list(reversed(binaries))
                for key in order:
                    elapsed, output = invocation(binaries[key], option, env, cwd)
                    assert output == expected
                    samples[key].append(elapsed)
            print(option, "checkout" if cwd == checkout else "outside-checkout", "first_route_ms", {k: round(v[0], 3) for k, v in initial.items()},
                  "median_ms", {k: round(median(v), 3) for k, v in samples.items()}, flush=True)
        for profile in ("", "codex"):
            configured = {**env, "SEMIO_REPO_MCP_CLIENT": profile}
            expected = mcp(direct, configured)
            assert expected[1][0]["tools"]
            front = mcp(thin, configured)
            bypass = mcp(thin, {**configured, "SEMIO_MCP_FRONT": "1"})
            assert front[0][0] == {
                "protocolVersion": expected[0][0]["protocolVersion"],
                "capabilities": {"tools": {"listChanged": True}},
                "serverInfo": {"name": expected[0][0]["serverInfo"]["name"], "version": "front"},
            }
            assert front[1][0] == expected[1][0]
            assert bypass == expected
            assert (root / "front" / f"repo-{profile or 'default'}.json").is_file()
            print("mcp", profile or "standard", len(expected[1][0]["tools"]),
                  "tool-wire-bytes-equal", front[1] == expected[1], flush=True)
        verify_process(thin, root, args.publish, args.fake, env)
        print("raw argv, exit 37, and SIGTERM preserved", flush=True)


if __name__ == "__main__":
    main()
