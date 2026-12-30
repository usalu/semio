#!/usr/bin/env python3
"""🪓️ Cargo test runner that runs a slow libtest binary in several processes: every listed test exactly once, one merged libtest report.

Switch on with CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER="python3 -I <this file>"; the variable is in no compiler unit key.
Split are the editor and viewer `integration` binaries and the binary stems of SEMIO_TEST_SPLIT_ALSO (comma separated);
SEMIO_TEST_SPLIT_PROCESSES caps the processes (default 4, 1 switches splitting off). Every other binary is replaced by itself.
"""
import os
import re
import signal
import subprocess
import sys
import threading
import time

PROCESSES = 4
PROCESS_MEGABYTES = int(os.environ.get("SEMIO_TEST_SPLIT_MEGABYTES", "300"))
RESULT = re.compile(r"^test (.+?)(?: - should panic)? \.\.\. (ok|FAILED|ignored(?:, .*)?)$")
SUMMARY = re.compile(r"^test result: \w+\. \d+ passed; \d+ failed; \d+ ignored; \d+ measured; \d+ filtered out")
FLAGS = {"--exact", "--nocapture", "--show-output", "--ignored", "--include-ignored"}
VALUED = {"--skip", "--test-threads"}


def parse(arguments):
    """🏷️ Separates what selects tests from what every child needs; None for arguments this runner does not split."""
    selection, passed, index = [], [], 0
    while index < len(arguments):
        word = arguments[index]
        name, equals, value = word.partition("=")
        if name in VALUED:
            if not equals:
                index += 1
                if index == len(arguments):
                    return None
                value = arguments[index]
            if name == "--skip":
                selection += [name, value]
            elif value == "1":
                return None
            else:
                passed += [name, value]
        elif word in FLAGS:
            if word != "--exact":
                passed.append(word)
            if word not in ("--nocapture", "--show-output"):
                selection.append(word)
        elif word.startswith("-"):
            return None
        else:
            selection.append(word)
        index += 1
    return selection, passed


def wanted(binary):
    stem = re.sub(r"-[0-9a-f]{16}$", "", os.path.basename(binary))
    if stem in os.environ.get("SEMIO_TEST_SPLIT_ALSO", "").split(","):
        return True
    return stem == "integration" and os.environ.get("CARGO_PKG_NAME", "").endswith(("-editor", "-viewer"))


def listing(binary, selection):
    done = subprocess.run([binary, "--list", "--format", "terse", *selection], stdout=subprocess.PIPE, universal_newlines=True, errors="replace")
    if done.returncode:
        return None
    return [line[: -len(": test")] for line in done.stdout.splitlines() if line.endswith(": test")]


def affordable():
    """🧠️ Processes the machine can hold now: one is paid by the booking of the run, further ones need spare memory above the broker's floor; unknown means the cap."""
    try:
        status = subprocess.run(["repo", "--language=en", "capacity", "status"], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, universal_newlines=True, timeout=20).stdout
        sample = re.search(r"(\d+) MB available of \d+ MB \(floor (\d+) MB", status)
        return 1 + max(0, int(sample[1]) - int(sample[2])) // PROCESS_MEGABYTES
    except (OSError, subprocess.SubprocessError, TypeError):
        return PROCESSES


class Child:
    """🧒️ One process of the split binary: result lines are printed as they arrive, everything else is kept whole."""

    def __init__(self, number, binary, names, passed, say):
        self.number, self.names, self.say = number, names, say
        self.results, self.rest, self.errors = {}, [], []
        self.process = subprocess.Popen([binary, "--exact", *passed, *names], stdout=subprocess.PIPE, stderr=subprocess.PIPE, universal_newlines=True, errors="replace")
        self.readers = [threading.Thread(target=self.read_output), threading.Thread(target=lambda: self.errors.extend(self.process.stderr))]
        for reader in self.readers:
            reader.start()

    def read_output(self):
        for line in self.process.stdout:
            line = line.rstrip("\n")
            found = RESULT.match(line)
            if found and found[1] in self.names and found[1] not in self.results:
                self.results[found[1]] = found[2]
                self.say(line)
            elif line.startswith("test ") and line.endswith("has been running for over 60 seconds"):
                self.say(line)
            else:
                self.rest.append(line)

    def finish(self):
        status = self.process.wait()
        for reader in self.readers:
            reader.join()
        return status

    def sections(self):
        """📑️ The captured blocks between the libtest headings: successes and failures details, without names and summary."""
        lines, found, current = self.rest, {"successes": [], "failures": []}, None
        for index, line in enumerate(lines):
            if line in ("successes:", "failures:"):
                following = next((row for row in lines[index + 1 :] if row), "")
                current = found[line[:-1]] if following.startswith("---- ") else None
            elif SUMMARY.match(line):
                current = None
            elif current is not None:
                current.append(line)
        return found

    def noise(self):
        """📣️ Output outside the libtest report, as --nocapture produces it."""
        kept, skipping = [], False
        for line in self.rest:
            if line in ("successes:", "failures:"):
                skipping = True
            if not skipping and line and not re.match(r"^running \d+ tests?$", line) and not SUMMARY.match(line):
                kept.append(line)
        return kept


def main(argv):
    if not argv:
        print("usage: test-split-runner.py <test binary> [libtest arguments]", file=sys.stderr)
        return 2
    binary, arguments = argv[0], argv[1:]
    parsed = parse(arguments)
    cap = int(os.environ.get("SEMIO_TEST_SPLIT_PROCESSES", PROCESSES))
    if parsed is None or cap < 2 or not wanted(binary):
        os.execv(binary, [binary, *arguments])
    selection, passed = parsed
    names, everything = listing(binary, selection), listing(binary, ["--include-ignored"])
    processes = min(cap, len(names or []) // 2, affordable()) if names else 0
    if processes < 2 or everything is None:
        os.execv(binary, [binary, *arguments])
    started, lock, children = time.monotonic(), threading.Lock(), []

    def say(text):
        with lock:
            sys.stdout.write(text + "\n")
            sys.stdout.flush()

    stopped = []

    def stop(number, _frame):
        stopped.append(number)
        for child in children:
            if child.process.poll() is None:
                child.process.send_signal(number)

    for number in (signal.SIGTERM, signal.SIGINT, signal.SIGHUP):
        signal.signal(number, stop)
    say(f"[test-split] {len(names)} tests in {processes} processes")
    say(f"\nrunning {len(names)} tests")
    for index in range(processes):
        if not stopped:
            children.append(Child(index + 1, binary, names[index::processes], passed, say))
    statuses = [child.finish() for child in children]
    if stopped:
        return 128 + stopped[0]

    failed, broken = [], []
    for child, status in zip(children, statuses):
        missing = [name for name in child.names if name not in child.results]
        failed += [name for name in child.names if child.results.get(name) == "FAILED"]
        ran = any(SUMMARY.match(line) for line in child.rest)
        if missing or not ran or (status and "FAILED" not in child.results.values()):
            ended = f"signal {signal.Signals(-status).name}" if status < 0 else f"exit code {status}"
            for name in missing:
                say(f"test {name} ... FAILED")
            failed += missing or [f"test-split process {child.number}"]
            broken.append(f"process {child.number} ended with {ended}; tests without a result: {', '.join(missing) or 'none'}")
        for label, lines in (("output", child.noise()), ("stderr", [line.rstrip("\n") for line in child.errors])):
            if lines:
                say(f"\n--- test-split process {child.number} {label} ---\n" + "\n".join(lines))
    for label in ("successes", "failures"):
        details = [line for child in children for line in child.sections()[label]]
        listed = sorted(failed) if label == "failures" else sorted(name for child in children for name, state in child.results.items() if state == "ok")
        if "--show-output" in passed and label == "successes" or label == "failures" and failed:
            if details:
                say(f"\n{label}:\n" + "\n".join(details).rstrip("\n"))
            say(f"\n{label}:\n" + "\n".join(f"    {name}" for name in listed))
    for line in broken:
        say(f"[test-split] {line}")
    passed_count = sum(state == "ok" for child in children for state in child.results.values())
    ignored = sum(state.startswith("ignored") for child in children for state in child.results.values())
    say(f"\ntest result: {'FAILED' if failed else 'ok'}. {passed_count} passed; {len(failed)} failed; {ignored} ignored; 0 measured; {len(everything) - len(names)} filtered out; finished in {time.monotonic() - started:.2f}s\n")
    return 101 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
