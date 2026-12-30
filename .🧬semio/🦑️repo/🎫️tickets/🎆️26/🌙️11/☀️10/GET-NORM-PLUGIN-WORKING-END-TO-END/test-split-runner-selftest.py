#!/usr/bin/env python3
"""🧪️ Self test of test-split-runner.py against a made-up libtest program: pass, fail, ignored, should panic, abort, filters, --nocapture, SIGTERM."""
import os
import re
import signal
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
RUNNER = os.path.join(HERE, "test-split-runner.py")
PROGRAM = """
#[cfg(test)]
mod t {
    #[test] fn pass_1() {} #[test] fn pass_2() {} #[test] fn pass_3() {} #[test] fn pass_4() {} #[test] fn pass_5() {}
    #[test] fn pass_6() { println!("said by pass_6") }
    #[test] fn fails() { panic!("first line of the panic\\nsecond line of the panic") }
    #[test] #[ignore = "not here"] fn ignored() {}
    #[test] #[should_panic] fn panics_as_expected() { panic!("expected") }
    #[test] fn aborts() { std::process::abort() }
    #[test] fn sleeps() { if std::env::var_os("SELFTEST_SLEEP").is_some() { std::thread::sleep(std::time::Duration::from_secs(120)) } }
}
"""
problems = []


def check(ok, text):
    if not ok:
        problems.append(text)


def run(binary, *arguments, **environment):
    env = {"PATH": "/usr/bin:/bin", "CARGO_PKG_NAME": "made-up-editor", **environment}
    done = subprocess.run([sys.executable, "-I", RUNNER, binary, *arguments], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, universal_newlines=True, env=env, timeout=60)
    return done.returncode, done.stdout


def results(output):
    return re.findall(r"^test (t::\w+)(?: - should panic)? \.\.\. (ok|FAILED|ignored)", output, re.M)


def summary(output):
    rows = re.findall(r"^test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored; 0 measured; (\d+) filtered out", output, re.M)
    return [(state, *map(int, counts)) for state, *counts in rows]


with tempfile.TemporaryDirectory() as scratch:
    source, binary, other = (os.path.join(scratch, name) for name in ("p.rs", "integration-0123456789abcdef", "unit-0123456789abcdef"))
    with open(source, "w") as file:
        file.write(PROGRAM)
    subprocess.run(["rustc", "--edition", "2021", "--test", source, "-o", binary], check=True)
    os.link(binary, other)

    code, out = run(binary, "--skip", "aborts")
    names = [name for name, _ in results(out)]
    check("in 4 processes" in out and "running 10 tests" in out, "splits ten tests into four processes")
    check(len(names) == 10 and len(set(names)) == 10, f"each test exactly once: {sorted(names)}")
    check(summary(out) == [("FAILED", 8, 1, 1, 1)] and code == 101, f"sums and exit code: {summary(out)} {code}")
    check("---- t::fails stdout ----" in out and "first line of the panic\nsecond line of the panic" in out, "whole panic text")
    check(out.count("running ") == 1 and "failures:\n    t::fails\n" in out, "one report")

    code, out = run(binary, "--skip", "aborts", "--skip", "fails")
    check(summary(out) == [("ok", 8, 0, 1, 2)] and code == 0, f"green run: {summary(out)} {code}")

    code, out = run(binary)
    states = dict(results(out))
    passed, failed, ignored = summary(out)[0][1:4]
    check(code == 101 and states.get("t::aborts") == "FAILED" and passed + failed + ignored == 11 and len(results(out)) == 11, f"an aborted process fails with its tests named: {summary(out)} {states}")
    check("ended with signal SIGABRT; tests without a result:" in out and "t::aborts" in out.split("without a result:")[1], "abort is reported")

    code, out = run(binary, "pass", "--nocapture")
    check(summary(out) == [("ok", 6, 0, 0, 5)] and "said by pass_6" in out and code == 0, f"filter and --nocapture: {summary(out)}")

    code, out = run(binary, "fails", "--nocapture")
    check("in " not in out.split("running")[0] and code == 101, "one selected test is not split")

    code, out = run(binary, "--skip=aborts", SEMIO_TEST_SPLIT_PROCESSES="1")
    check("[test-split]" not in out and code == 101, "switched off")

    code, out = run(other, "--skip", "aborts")
    check("[test-split]" not in out and summary(out) == [("FAILED", 8, 1, 1, 1)], "another binary runs unchanged")

    child = subprocess.Popen([sys.executable, "-I", RUNNER, binary, "--skip", "aborts"], stdout=subprocess.DEVNULL, env={"PATH": "/usr/bin:/bin", "CARGO_PKG_NAME": "made-up-editor", "SELFTEST_SLEEP": "1"})
    alive = lambda: subprocess.run(["pgrep", "-f", binary + " --exact"], stdout=subprocess.PIPE).stdout.split()
    for _ in range(100):
        if alive():
            break
        time.sleep(0.1)
    time.sleep(1)
    child.send_signal(signal.SIGTERM)
    check(child.wait(timeout=20) == 128 + signal.SIGTERM, "exit status after SIGTERM")
    time.sleep(0.5)
    check(not alive(), "no child survives SIGTERM")

print("\n".join(problems) or "test-split-runner: all checks passed")
sys.exit(1 if problems else 0)
