"""🧷 Holds back one line that calls a method no source defines yet, and puts it back once a source does. Usage: python3 held-line.py out|watch <file> <method>"""
import json, os, subprocess, sys, time

verb, path, method = sys.argv[1:]
HELD = os.path.join(os.path.dirname(os.path.abspath(__file__)), f"held-line-{method}.json")
ROOT = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"

def defined():
    found = subprocess.run(["grep", "-rlE", rf"\bfn {method}\b", ROOT, "--include=*.rs"], capture_output=True, text=True).stdout
    return any("/.cache/" not in line for line in found.splitlines())

if verb == "out" and not defined():
    lines = open(path, encoding="utf-8").read().split("\n")
    [index] = [i for i, line in enumerate(lines) if f".{method}(" in line]
    json.dump({"line": lines[index], "before": lines[index - 1], "after": lines[index + 1]}, open(HELD, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    del lines[index]
    open(path, "w", encoding="utf-8").write("\n".join(lines))
    print("taken out", path[-60:], index + 1)
elif verb == "watch":
    while not defined():
        time.sleep(60)
    held, text = json.load(open(HELD, encoding="utf-8")), open(path, encoding="utf-8").read()
    if f".{method}(" in text:
        print("already back")
    else:
        lines = text.split("\n")
        anchor = max(i for i, line in enumerate(lines) if "AppCommand::ReadConflicts" in line)
        end = next(i for i in range(anchor, len(lines)) if lines[i] == held["before"])
        lines.insert(end + 1, held["line"])
        open(path, "w", encoding="utf-8").write("\n".join(lines))
        print(time.strftime("%H:%M:%S"), "put back", method)
    os.remove(HELD)
