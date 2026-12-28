"""🖊️ Names for every missing module the machine that first published an import of it, and any published version. Usage (checkout root): author-of.py <paths.txt>."""
import datetime, glob, json, os, re, sys
want = [line for line in open(sys.argv[1], encoding="utf8").read().split("\n") if line]
root = "/Volumes/semio-store/v1/"; importers = {path: set() for path in want}
tails = {path: "/".join(path.split("/")[-2:]) if len(path.split("/")[-1]) < 9 else path.split("/")[-1] for path in want}
for folder, folders, files in os.walk("."):
    folders[:] = [name for name in folders if name not in ("node_modules", ".cache", ".git", "target", "🎫️tickets", "⚡️cache", "🗑️generated")]
    for name in files:
        if not name.endswith((".ts", ".tsx", ".mjs")): continue
        source = os.path.normpath(os.path.join(folder, name))
        try: text = open(source, encoding="utf8").read()
        except (OSError, UnicodeDecodeError): continue
        if not any(tail in text for tail in tails.values()): continue
        for target in re.findall(r"""["'](\.\.?/[^"'?]+)""", text):
            full = os.path.normpath(os.path.join(folder, target))
            if full in importers: importers[full].add(source)
events, published = {}, {}
sources = set().union(*importers.values())
for name in glob.glob(root + "origins/*/segments/*"):
    for line in open(name, errors="replace"):
        if '"put"' not in line: continue
        try: event = json.loads(line)
        except ValueError: continue
        if event["path"] in sources: events.setdefault(event["path"], []).append((event["hlc"], event["sha256"]))
        if event["path"] in importers: published.setdefault(event["path"], []).append((event["hlc"], event["sha256"][:10]))
when = lambda hlc: datetime.datetime.fromtimestamp(int(hlc[:13]) / 1000).strftime("%d %H:%M ") + hlc.split("-", 2)[2]
for path in want:
    first = []
    for source in importers[path]:
        target = os.path.relpath(path, os.path.dirname(source)); target = target if target.startswith(".") else "./" + target
        for hlc, sha in sorted(events.get(source, [])):
            try: text = open(f"{root}blobs/{sha[:2]}/{sha}", encoding="utf8", errors="replace").read()
            except OSError: continue
            if target in text: first.append((hlc, source)); break
    print(path[-80:], "| exists here" if os.path.exists(path) else "| missing", "| first import:", [(when(hlc), source[-45:]) for hlc, source in sorted(first)[:2]], "| published:", [(when(h), s) for h, s in sorted(published.get(path, []))[-2:]])
