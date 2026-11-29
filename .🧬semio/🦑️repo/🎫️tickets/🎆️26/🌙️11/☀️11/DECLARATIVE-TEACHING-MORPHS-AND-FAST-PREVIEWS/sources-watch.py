"""🔎 Ticket-local probe: which UI source files change while a browser batch runs (the handoff identity hashes all of them)? Args: seconds to watch."""
import hashlib, importlib, sys, time
sys.path.insert(0, ".")
b = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.🪟️presentation.🌐️browser.🐍️")
files = b.source_files()
digest = lambda: {str(p): (hashlib.sha256(p.read_bytes()).hexdigest() if p.is_file() else None) for p in files}
a = digest(); print("RESULT files", len(files))
time.sleep(float(sys.argv[1])); c = digest()
print("RESULT changed", [k for k in a if a[k] != c[k]])
