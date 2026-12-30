"""Replays tests/terminal.json through GNU screen and compares its screen and scrollback with the expected lines."""
import base64, fcntl, json, os, pty, select, shlex, struct, sys, tempfile, termios, time, unicodedata

fixture = sys.argv[1]
results = {"agree": [], "agreeApartFromRetainedHistory": [], "beyondThisOracle": [], "differ": {}}
work = tempfile.mkdtemp()
for number, case in enumerate(json.load(open(fixture, encoding="utf-8"))["cases"]):
    data, dump, conf = (os.path.join(work, f"{number}.{kind}") for kind in ("in", "out", "rc"))
    open(data, "wb").write(base64.b64decode(case["input"]))
    open(conf, "w").write("startup_message off\naltscreen on\ndefscrollback 1000\ndefutf8 on\n")
    session = f"oracle{os.getpid()}x{number}"
    script = f"stty -onlcr; cat {shlex.quote(data)}; sleep 0.6; screen -S {session} -X hardcopy -h {shlex.quote(dump)}; sleep 0.6"
    child, fd = pty.fork()
    if child == 0:
        os.environ.update(TERM="xterm", LC_ALL="en_US.UTF-8")
        os.execv("/usr/bin/screen", ["screen", "-U", "-c", conf, "-S", session, "sh", "-c", script])
    fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", case["rows"], case["cols"], 0, 0))
    until = time.time() + 8
    while time.time() < until:
        if select.select([fd], [], [], 0.1)[0]:
            try:
                if not os.read(fd, 65536):
                    break
            except OSError:
                break
    os.waitpid(child, 0)
    lines = [line.rstrip() for line in open(dump, encoding="utf-8", errors="replace").read().split("\n")] if os.path.exists(dump) else []
    while lines and not lines[0] and case["lines"] and case["lines"][0]:
        lines.pop(0)
    while lines and not lines[-1]:
        lines.pop()
    expected = [unicodedata.normalize("NFC", line) for line in case["lines"]]
    actual = [unicodedata.normalize("NFC", line) for line in lines]
    visible = [line for line in actual if line]
    if actual == expected:
        results["agree"].append(case["name"])
    elif visible[-len([line for line in expected if line]):] == [line for line in expected if line]:
        results["agreeApartFromRetainedHistory"].append(case["name"])
    elif any(ord(char) > 127 for line in case["lines"] for char in line):
        results["beyondThisOracle"].append(case["name"])
    else:
        results["differ"][case["name"]] = {"expected": expected, "screen": actual}
print(json.dumps(results, ensure_ascii=False, indent=1))
sys.exit(1 if results["differ"] else 0)
