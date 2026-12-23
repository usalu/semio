"""⏳️ Waits for a Cargo log to show a code error, a stalled capacity grant or the end of its script. Usage: wait-build.py <log> <process pattern> [all]"""
import re, subprocess, sys, time

log, process = sys.argv[1:3]
began = time.time()


def read():
    text = open(log, errors="ignore").read()
    found = [m[0] for m in re.finditer(r"^error(?:\[E\d+\])?: (?!could not compile|build failed|aborting)[^\n]*\n(?:(?!\n).*\n){0,9}", text, re.M)]
    return text, list(dict.fromkeys("\n".join(line[:260] for line in one.splitlines()[:9]) for one in found))


while time.time() - began < 560:
    text, errors = read()
    if subprocess.run(["pgrep", "-f", process], capture_output=True).returncode:
        print("ENDED")
        break
    if errors and len(sys.argv) < 4:
        break
    if text.count("parent capacity grant is not") > 6:
        print("STALL")
        break
    time.sleep(8)
text, errors = read()
print(time.strftime("%H:%M:%S"), len(re.findall(r"^\s+(?:Compiling|Checking)", text, re.M)), "units", len(errors), "errors")
print("\n\n".join(errors)[:9000])
print(*re.findall(r"^test result.*|^test .*FAILED.*", text, re.M)[-40:], sep="\n")
print("...", text[-250:])
