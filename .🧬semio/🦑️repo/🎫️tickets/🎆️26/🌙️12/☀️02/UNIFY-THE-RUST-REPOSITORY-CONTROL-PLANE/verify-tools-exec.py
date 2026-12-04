"""🧪️ Compare lightweight tool execution with independent OS process launches."""
import json
import os
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ticket = Path(__file__).resolve().parent
root = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
generated = ticket / "🗑️generated"
direct = Path(sys.argv[1]).resolve()
reference = Path(sys.argv[2]).resolve()
node = shutil.which("node")
assert node, "Registered Node executable required"

with tempfile.TemporaryDirectory(prefix="tx-", dir=generated) as scratch:
    work = Path(scratch)
    isolated = work / direct.name
    try:
        os.link(direct, isolated)
    except OSError:
        shutil.copy2(direct, isolated)
    if os.name == "posix":
        fallback = work / "repo-build"
        fallback.write_text("#!/bin/sh\nprintf 'fallback was selected\\n' >&2\nexit 99\n")
        fallback.chmod(0o755)
    else:
        shutil.copy2(node, work / "repo-build.exe")
    env = dict(os.environ, SEMIO_WORKSPACE_ROOT=str(root), SEMIO_RUN_DIRECTORY=str(work),
               SEMIO_TOOL_NODE=node, SEMIO_BUILD_SERVICE="off", SEMIO_LANGUAGE="en",
               VSCODE_INJECTION="must be dropped", NODE_OPTIONS="--no-warnings")
    case = work / "child.cjs"
    case.write_text("""
const fs = require("node:fs");
const input = fs.readFileSync(0);
const { SEMIO_LANGUAGE, SEMIO_TOOL_RUN, SEMIO_RUN_DIRECTORY, NODE_OPTIONS, VSCODE_INJECTION } = process.env;
process.stdout.write(JSON.stringify({
  args: process.argv.slice(2), cwd: process.cwd(), tty: !!process.stdout.isTTY,
  language: SEMIO_LANGUAGE, tool: SEMIO_TOOL_RUN, run: SEMIO_RUN_DIRECTORY,
  filtered: !NODE_OPTIONS && !VSCODE_INJECTION, input: input.toString("base64")
}) + "\\n");
process.stderr.write("child error stream\\n");
process.exitCode = 19;
""")
    tail = [str(case), "", "two words", "🎫️", "--lang=en", "--", "--help"]
    body = bytes(range(256)) * 300

    def run(program, arguments, environment=env, cwd=root):
        return subprocess.run([str(program), *arguments], cwd=cwd, env=environment,
                              input=body, capture_output=True, timeout=30)

    def assert_native(child):
        image = subprocess.check_output(["ps", "-p", str(child.pid), "-o", "comm="], text=True).strip()
        assert Path(image).name == isolated.name, image

    clean = {key: value for key, value in env.items() if key not in {"NODE_OPTIONS", "VSCODE_INJECTION"}}
    clean.update(SEMIO_LANGUAGE="de", SEMIO_TOOL_RUN="node")
    oracle = run(node, tail, clean, work)
    arguments = ["tools", "exec", "--cwd", str(work), "--light", "node", "--lang=de", "--", *tail]
    prior = run(reference, arguments)
    native = run(isolated, arguments)
    for result in (prior, native):
        assert result.returncode == oracle.returncode == 19, (result.args, result.returncode, result.stderr)
        assert json.loads(result.stdout) == json.loads(oracle.stdout), (result.args, result.stdout)
        assert result.stderr == oracle.stderr == b"child error stream\n", (result.args, result.stderr)
    print("Node stdin bytes, UTF-8/empty arguments, stdout, stderr, status, cwd and sanitized environment agree")

    if shutil.which("cc") and os.name == "posix":
        env["SEMIO_TOOL_CC"] = shutil.which("cc")
        native = run(isolated, ["tools", "exec", "--light", "cc", "--", "--version"])
        oracle = run(env["SEMIO_TOOL_CC"], ["--version"])
        assert native.returncode == oracle.returncode == 0, native.stderr
        assert native.stdout == oracle.stdout and native.stderr == oracle.stderr
        flags = ["-E", "-x", "c", "-"]
        compile_input = b"#define RESULT 714\nRESULT\n"
        compiler = subprocess.Popen([isolated, "tools", "exec", "--light", "cc", "--", *flags],
                                    cwd=root, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        try:
            time.sleep(0.1)
            assert_native(compiler)
            compiled = compiler.communicate(compile_input, timeout=10)
            direct_compile = subprocess.run([env["SEMIO_TOOL_CC"], *flags], cwd=root, env=env,
                                            input=compile_input, capture_output=True, timeout=10)
            assert compiler.returncode == direct_compile.returncode == 0
            assert compiled == (direct_compile.stdout, direct_compile.stderr)
        finally:
            if compiler.poll() is None:
                compiler.kill()
                compiler.wait()
        print("Native compiler version and preprocessing agree with direct launches")

    if os.name == "posix":
        fallback_env = dict(env, REPO_ROOT=os.fsdecode(b"\xff"))
        for request in (
            ["tools", "exec", "node", "--", "--light"],
            ["tools", "exec", "--light", "cargo", "--", "--version"],
            ["tools", "exec", "--light", "rustup", "--", "run", "nightly", "cargo", "check"],
            ["tools", "exec", "--light", "bun", "--", "test"],
        ):
            refused = run(isolated, request, fallback_env)
            assert refused.returncode == 99 and b"fallback was selected" in refused.stderr, (request, refused)
        print("Mandatory admission and test namespaces retain their existing route")

        terminal_case = "JSON.stringify([!!process.stdin.isTTY, !!process.stdout.isTTY, !!process.stderr.isTTY])"
        terminal_arguments = ["tools", "exec", "--light", "node", "--", "-p", terminal_case]
        master, slave = os.openpty()
        try:
            for program in (reference, isolated):
                result = subprocess.run([program, *terminal_arguments], cwd=root, env=env, stdin=slave, capture_output=True, timeout=30)
                assert result.returncode == 0 and result.stdout == b"[true,false,false]\n", (program, result.stderr)
        finally:
            os.close(slave)
            os.close(master)
        print("Both launchers preserve terminal stdin while forwarding tool output")

        for program in (reference, isolated):
            killed = run(program, ["tools", "exec", "--light", "node", "--", "-e", "process.kill(process.pid, 'SIGTERM')"])
            assert killed.returncode == 128 + signal.SIGTERM, killed.stderr
        sleeping = subprocess.Popen([isolated, "tools", "exec", "--light", "node", "--", "-e",
                                     "process.stdout.write('ready\\n'); setInterval(()=>{},1000);"],
                                    cwd=root, env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        try:
            assert sleeping.stdout.readline() == b"ready\n"
            assert_native(sleeping)
            sleeping.send_signal(signal.SIGTERM)
            assert sleeping.wait(timeout=5) == 128 + signal.SIGTERM
        finally:
            if sleeping.poll() is None:
                sleeping.kill()
                sleeping.wait()
        stubborn = subprocess.Popen([isolated, "tools", "exec", "--light", "node", "--", "-e",
                                     "process.on('SIGTERM',()=>{}); process.stdout.write('ready\\n'); setInterval(()=>{},1000);"],
                                    cwd=root, env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        try:
            assert stubborn.stdout.readline() == b"ready\n"
            stubborn.send_signal(signal.SIGTERM)
            assert stubborn.wait(timeout=8) == 128 + signal.SIGTERM
        finally:
            if stubborn.poll() is None:
                stubborn.kill()
                stubborn.wait()
        print("The actual parent is the Rust executable, and signals and cancellation preserve the signal status")
