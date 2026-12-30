"""🔁️ Proves that a rerun of an author script keeps the patched provenance: reruns each, compares the candidate, and restores the candidate bytes: `python3 slot.py python3 rerun-authors.py <slug...>`."""
import json, pathlib, subprocess, sys

HERE = pathlib.Path(__file__).parent
for slug in sys.argv[1:]:
    folder = HERE / "assets" / slug
    candidate = folder / "🔣️.json"
    before = candidate.read_bytes()
    run = subprocess.run([sys.executable, f"author-{slug}.py", *(["areas.json"] if (folder / "areas.json").exists() else [])], cwd=folder, capture_output=True, text=True, stdin=subprocess.DEVNULL, timeout=900)
    after = candidate.read_bytes()
    same = json.loads(after) == json.loads(before)
    notes = json.loads(after)["asset"]["provenance"].get("notes") or {}
    if after != before:
        candidate.write_bytes(before)
    print(slug, run.returncode, "same" if same else "DIFFERENT", "notes kept" if "general knowledge" in notes.get("en", "") else "NOTES LOST", (run.stderr.strip().splitlines() or [""])[-1][:200], flush=True)
