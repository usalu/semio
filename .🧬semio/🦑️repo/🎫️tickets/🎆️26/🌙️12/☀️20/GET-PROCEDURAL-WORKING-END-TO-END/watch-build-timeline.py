"""⏱️ Follows the logs of a component build and appends when each pass and component starts and ends to 🗑️generated/build-timeline.txt; returns at a fault, a capacity refusal, a finished step or the end of the build.
Usage: python3 watch-build-timeline.py <variant> <log name below 🗑️generated>"""
import glob, json, os, re, subprocess, sys, time

here = os.path.dirname(os.path.abspath(__file__))
generated = os.path.join(here, "🗑️generated")
variant, name = sys.argv[1], sys.argv[2]
main = os.path.join(generated, name)
timeline = os.path.join(generated, "build-timeline.txt")
state = os.path.join(generated, "build-timeline.state.json")
seen = json.load(open(state)) if os.path.exists(state) else {"at": {}, "started": [], "events": 0}


def note(text):
    with open(timeline, "a", encoding="utf8") as output:
        output.write(f"{time.strftime('%H:%M:%S')} {text}\n")
    print(text, flush=True)


def fresh(path):
    """📜️ The complete lines appended to a log since the last look."""
    size = os.path.getsize(path)
    offset = seen["at"].get(path, 0)
    if size < offset:
        offset = 0
    with open(path, "rb") as source:
        source.seek(offset)
        data = source.read()
    end = data.rfind(b"\n") + 1
    seen["at"][path] = offset + end
    return data[:end].decode("utf8", "replace").splitlines()


while True:
    stop = False
    for path in [main, *sorted(glob.glob(glob.escape(main) + ".describe.*")), *sorted(glob.glob(glob.escape(main) + ".run.*"))]:
        if not os.path.exists(path):
            continue
        label = os.path.basename(path)[len(name):].lstrip(".") or "script"
        for line in fresh(path):
            if path == main:
                if re.match(r"(DESCRIBE|CONTINUE|START|EXIT|BLOCKED|SNAPSHOT)", line):
                    note(f"{label}: {line[:200]}")
                    stop = stop or line.startswith(("EXIT", "BLOCKED", "DESCRIBE exit"))
                continue
            if line.startswith('{"reason":"compiler-artifact"'):
                try:
                    message = json.loads(line)
                except ValueError:
                    continue
                if "cdylib" in message["target"]["crate_types"] and any(file.endswith(".wasm") for file in message["filenames"]):
                    note(f"{label}: component compiled: {message['target']['name']}")
                continue
            found = re.match(r"\s*Compiling (semio-\S*(?:component|plugin|extension)\S*) ", line)
            if found and found[1] not in seen["started"] and re.search(r"-component$|flow-extension|-plugin$", found[1]):
                seen["started"].append(found[1])
                note(f"{label}: component compiling: {found[1]}")
            elif line.startswith(("[component", "[snapshot] source root", "Descriptor emitter is stale", "components describe:")) or "[playground:stage:" in line and "still running" not in line:
                note(f"{label}: {line[:200]}")
            elif re.match(r"error(\[|:)", line) or "Capacity execution failed" in line or "NOT RUN (capacity" in line:
                note(f"{label}: {line[:300]}")
                stop = True
            elif re.match(r"\s*--> ", line) and stop:
                note(f"{label}: {line.strip()[:300]}")
    json.dump(seen, open(state, "w"))
    alive = subprocess.run(["pgrep", "-f", f"bash .*start-build.sh {variant}"], capture_output=True).returncode == 0
    if stop or not alive:
        print("build alive" if alive else "build gone")
        break
    time.sleep(10)
