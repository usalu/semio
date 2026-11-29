"""🔎 Ticket-local probe: group the UI source files of the handoff identity by folder and list the ones modified in the last 30 minutes."""
import collections, importlib, os, sys, time
sys.path.insert(0, ".")
b = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.🪟️presentation.🌐️browser.🐍️")
files = b.source_files(); root = os.getcwd()
count = collections.Counter("/".join(os.path.relpath(p, root).split("/")[:4]) for p in files)
for k, v in count.most_common(15): print("RESULT", v, k)
for p in files:
    if time.time() - os.path.getmtime(p) < 1800: print("RESULT recent", os.path.relpath(p, root), int((time.time() - os.path.getmtime(p)) / 60), "min")
