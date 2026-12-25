"""🛡️ While a build of the given log name runs, removes a module declaration that replication put twice into the DAG model file (g1-m07 republished a stale copy on 24 December 2026): duplicate-guard.py <log-name>"""
import pathlib, subprocess, sys, time
root = pathlib.Path(__file__).resolve().parents[7]
model = root / "🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🕸️dag/🗃️model/🦀️.rs"
start = '#[path = "🔷️silhouette/🦀️.rs"]'
while subprocess.run(["pgrep", "-f", f"rust-run.sh [a-z]* {sys.argv[1]}"], capture_output=True).returncode == 0:
    text = model.read_text(encoding="utf8")
    first = text.find(start)
    second = text.find(start, first + 1)
    if second > 0:
        end = text.index("\n\n", second) + 2
        if text[second:end].strip() == text[first:text.index("\n\n", first)].strip():
            model.write_text(text[:second] + text[end:], encoding="utf8")
            print(time.strftime("%H:%M:%S"), "removed the duplicate", flush=True)
    time.sleep(15)
