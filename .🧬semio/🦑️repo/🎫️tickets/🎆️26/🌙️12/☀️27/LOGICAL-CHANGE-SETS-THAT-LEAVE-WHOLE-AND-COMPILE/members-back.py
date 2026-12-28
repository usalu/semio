"""↩️ Puts back what a worker's change took out of a workspace manifest although the package is there: a member or a `path` entry whose `Cargo.toml` exists on the hub and belongs to this workspace (its own `workspace`, else the nearest `[workspace]` above). Everything else of the change stays. A package that is missing here, that belongs to another workspace or that the manifest now excludes stays out. After the write both the manifest loads (`cargo metadata --no-deps --offline`) or the worker's text comes back. For a lock it only names packages of ours that went missing. The main session's standing yes of 27 December.

Usage: python3 -I members-back.py --watch [--minutes n] | --test <old blob> <new blob> <workspace manifest>; the watch ends (exit 1) when it did or found something, and goes on where it stopped when started again."""
import glob
import hashlib
import json
import os
import re
import subprocess
import sys
import time

ROOT = "/Users/ueli/Documents/semio"
HOME = os.path.expanduser("~/.local/share/semio/")
STORE = "/Users/Shared/semio-store/v1/"
STATE = HOME + "members-back-state.json"
APPLY = ROOT + "/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py"
MEMBER = re.compile(r'^\s*"([^"]+)",?\s*$')


def blob(sha):
    found = glob.glob(f"{STORE}blobs/{sha[:2]}/{sha}*") if sha else []
    return open(found[0], encoding="utf8").read() if found else None


def listed(text, name):
    start = re.search(rf"^{name}\s*=\s*\[", text, re.M)
    return re.findall(r'"([^"]+)"', text[start.end():text.index("]", start.end())]) if start else []


def paths(text):
    entries, table = {}, None
    for line in text.split("\n"):
        head = re.match(r"^\[(.+)\]\s*$", line)
        if head:
            table = head[1]
        inline = re.match(r'^([\w-]+)\s*=\s*\{.*\bpath\s*=\s*"([^"]+)"', line)
        if inline and table and table.endswith("dependencies"):
            entries[f"{table}|{inline[1]}"] = (inline[2], [line])
        single = re.match(r'^path\s*=\s*"([^"]+)"', line)
        if single and table and ".dependencies." in f".{table}":
            entries[table] = (single[1], None)
    return entries


def block(text, table):
    lines = text.split("\n")
    start = lines.index(f"[{table}]")
    end = next((index for index in range(start + 1, len(lines)) if lines[index].startswith("[")), len(lines))
    return lines[start:end]


def owner(package):
    manifest = package + "/Cargo.toml"
    text = open(manifest, encoding="utf8").read()
    part = text[text.index("[package]"):] if "[package]" in text else ""
    named = re.search(r'^workspace\s*=\s*"([^"]+)"', part.split("\n[", 1)[0], re.M)
    folder = os.path.normpath(os.path.join(package, named[1])) if named else os.path.dirname(package) or "."
    while True:
        if os.path.exists(os.path.join(folder, "Cargo.toml")) and re.search(r"^\[workspace\]", open(os.path.join(folder, "Cargo.toml"), encoding="utf8").read(), re.M):
            return folder
        if folder in (".", "", "/"):
            return None
        folder = os.path.dirname(folder) or "."


def restored(old, new, manifest):
    home, excluded, back, out = os.path.dirname(manifest) or ".", set(listed(new, "exclude")), [], []
    lines = new.split("\n")

    def belongs(relative):
        package = os.path.normpath(os.path.join(home, relative))
        if not os.path.exists(package + "/Cargo.toml"):
            return "missing here"
        if relative in excluded:
            return "excluded now"
        held = owner(package)
        return None if held is not None and os.path.normpath(held) == os.path.normpath(home) else f"belongs to {held}"

    before, after = listed(old, "members"), set(listed(new, "members"))
    for index, member in enumerate(before):
        if member in after or re.search(r"[*?\[]", member):
            continue
        reason = belongs(member)
        if reason:
            out.append((member, reason))
            continue
        line = next(line for line in old.split("\n") if MEMBER.match(line) and MEMBER.match(line)[1] == member)
        anchor = next((other for other in reversed(before[:index]) if other in set(listed("\n".join(lines), "members"))), None)
        start = next(position for position, text in enumerate(lines) if re.match(r"^members\s*=\s*\[", text))
        place = next(position for position, text in enumerate(lines) if position > start and MEMBER.match(text) and MEMBER.match(text)[1] == anchor) if anchor else start
        lines.insert(place + 1, line)
        back.append(member)
    kept = paths(new)
    for name, (relative, inline) in paths(old).items():
        if name in kept or not name.startswith("workspace.dependencies"):
            continue
        reason = belongs(relative)
        if reason:
            out.append((name, reason))
        elif inline:
            lines.insert(lines.index("[workspace.dependencies]") + 1, inline[0])
            back.append(name)
        else:
            lines = "\n".join(lines).rstrip("\n").split("\n") + [""] + block(old, name)
            back.append(name)
    return "\n".join(lines), back, out


def loads(manifest):
    done = subprocess.run(["nice", "cargo", "metadata", "--offline", "--no-deps", "--format-version", "1", "--manifest-path", manifest], stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, timeout=300)
    return done.returncode == 0, done.stderr.decode("utf8", "replace")[:300]


def put(manifest, live, text, note):
    stage = f"members-back-{time.strftime('%m%d-%H%M%S')}-stage"
    file = f"{HOME}{stage}/tree/{manifest}"
    os.makedirs(os.path.dirname(file), exist_ok=True)
    open(file, "w", encoding="utf8").write(text)
    json.dump({"version": 1, "id": stage, "lane": "agent", "title": note, "bases": {manifest: hashlib.sha256(live.encode()).hexdigest()}, "deletes": []}, open(f"{HOME}{stage}/stage.json", "w"), ensure_ascii=False, indent=1)
    return " True " in subprocess.run(["python3", "-I", APPLY, stage, "--write"], stdout=subprocess.PIPE).stdout.decode("utf8", "replace"), stage


def ours(lock):
    return {part[1] for part in (re.search(r'^name = "([^"]+)"', chunk, re.M) for chunk in lock.split("[[package]]")[1:] if "\nsource = " not in chunk) if part}


def handle(event, origin, before):
    path, new, old = event["path"], blob(event["sha256"]), blob(event.get("base")) or before
    when = time.strftime("%T", time.localtime(int(event["hlc"][:13]) / 1000))
    if new is None or old is None:
        return f"{when} {origin} {path}: the text before or after is not in the store, look by hand"
    if path.endswith("Cargo.lock"):
        gone = sorted(ours(old) - ours(new))
        return f"LOCK {when} {origin} {path} lost {len(gone)} of our packages: {', '.join(gone[:12])}" if gone else None
    if not re.search(r"^\[workspace\]", old, re.M):
        return None
    _, back, out = restored(old, new, path)
    if not back:
        return None
    for _ in range(20):
        live = open(path, encoding="utf8").read()
        if live == new or not set(back) - set(listed(live, "members")) - set(paths(live)):
            break
        time.sleep(15)
    text, back, out = restored(old, live, path)
    if not back:
        return None
    done, stage = put(path, live, text, f"Members back that {origin} took out at {when}: their packages are here")
    good, why = loads(path) if done else (False, "live moved, nothing written")
    if done and not good:
        put(path, text, live, "Taken back: the manifest did not load")
    return f"MEMBERS BACK {time.strftime('%T')} {path}, taken out by {origin} at {when}: {back} | stay out: {out} | written {done}, loads {good} {why} | {stage}"


def watch(minutes):
    end = time.time() + minutes * 60
    told = json.load(open(STATE)) if os.path.exists(STATE) else {}
    first = not told
    print(time.strftime("%T"), "watching what is new in the journals", "from now on" if first else "since the last run", flush=True)
    sizes, last = {}, {}
    while time.time() < end:
        events = []
        for journal in glob.glob(STORE + "origins/*/segments/*.jsonl"):
            size, offset = os.path.getsize(journal), sizes.get(journal, 0)
            if size <= offset or os.path.getmtime(journal) < time.time() - 3 * 86400:
                continue
            with open(journal, "rb") as file:
                file.seek(offset)
                data = file.read(size - offset)
            whole = data.rfind(b"\n") + 1
            sizes[journal] = offset + whole
            place = offset
            for raw in data[:whole].split(b"\n"):
                fresh, line = place >= told.get(journal, 0) and not first, raw.decode("utf8", "replace")
                place += len(raw) + 1
                if "Cargo.toml\"" in line or "Cargo.lock\"" in line:
                    event = json.loads(line)
                    if event.get("sha256"):
                        events.append((event["hlc"], journal.split("/")[-3], event, fresh))
        found = []
        for _, origin, event, fresh in sorted(events, key=lambda row: row[0]):
            before = last.get(event["path"])
            last[event["path"]] = event["sha256"]
            if fresh and origin != "g1-server":
                line = handle(event, origin, blob(before))
                if line:
                    found.append(line)
        told, first = dict(sizes), False
        json.dump(told, open(STATE + ".part", "w"))
        os.replace(STATE + ".part", STATE)
        if found:
            print("\n".join(found), flush=True)
            return 1
        time.sleep(30)
    return 0


def main():
    os.chdir(ROOT)
    if sys.argv[1] == "--test":
        text, back, out = restored(blob(sys.argv[2]), blob(sys.argv[3]), sys.argv[4])
        print("back", back, "\nout", out, "\nequal to the old text", text == blob(sys.argv[2]), "| sha", hashlib.sha256(text.encode()).hexdigest()[:8])
        return 0
    return watch(int(sys.argv[sys.argv.index("--minutes") + 1]) if "--minutes" in sys.argv else 600)


if __name__ == "__main__":
    sys.exit(main())
