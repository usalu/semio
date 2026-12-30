"""📏️ Installs that are measured: a first one that does not count (it fills the new lane), an unchanged one, and one with one added line.

python3 -I measure-install.py [--skip-first] [--check]
--skip-first: an install that already ran counts as the first. --check: says what the run would use and installs nothing.
A pause for saving files is announced by the coordinator, never by this script; it waits for nothing."""
import hashlib, json, os, pathlib, re, shutil, subprocess, sys, time

here = pathlib.Path(__file__).resolve()
ticket = here.parents[2]
repo = next(p for p in here.parents if (p / "Cargo.lock").is_file() and (p / "🧰️framework").is_dir())
out = ticket / "🗑️generated"
leaf = repo / os.environ.get("LEAF_FILE", "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🦀️.rs")
marker = b"\n// measure-install leaf change\n"
home = pathlib.Path.home() / ".local/share/semio/repo"

def installed():
    generation = json.loads((home / "current.json").read_text())["generation"]
    facts = json.loads((home / "g" / generation / "release-source.json").read_text())
    binary = home / "g" / generation / facts["binary"]["name"]
    return {"generation": generation[:12], "source": facts["source"][:12], "bytes": binary.stat().st_size, "sha256": hashlib.sha256(binary.read_bytes()).hexdigest()}

def run(label):
    log = out / f"measure-{label}.log"
    print(f"{label}: installing, log {log}", flush=True)
    started = time.monotonic()
    with open(log, "wb") as sink:
        code = subprocess.run(["repo", "run", "repo-mcp:install"], cwd=repo, stdout=sink, stderr=subprocess.STDOUT, env={**os.environ, "SEMIO_LANGUAGE": "en"}).returncode
    seconds = round(time.monotonic() - started)
    text = log.read_text("utf8", "replace")
    units = []
    for line in text.splitlines():
        if '"reason":"compiler-artifact"' in line and '"fresh":false' in line:
            found = re.search(r'"target":\{.*?"name":"([^"]+)"', line)
            units.append(found.group(1) if found else "?")
    notes = sorted({line.strip()[:200] for line in text.splitlines() if re.search(r"Build root|Implementation of the build root|Reusing the finished build|still running: promotion", line)})
    row = {"label": label, "exit": code, "seconds": seconds, "unitsRebuilt": len(units), "compilingLines": len(re.findall(r"^\s*Compiling ", text, re.M)), "units": units[:12], "installed": installed(), "notes": notes[:12]}
    print(json.dumps(row, ensure_ascii=False), flush=True)
    return row

out.mkdir(exist_ok=True)
skip = "--skip-first" in sys.argv[1:]
assert set(sys.argv[1:]) <= {"--skip-first", "--check"}, __doc__
ready = {"repo": shutil.which("repo"), "lineGoesInto": str(leaf.relative_to(repo)), "lineAlreadyThere": marker in leaf.read_bytes(), "freeGiB": round(shutil.disk_usage(repo).free / 2**30, 1), "installed": installed()}
if "--check" in sys.argv[1:]:
    print(json.dumps(ready, ensure_ascii=False))
    sys.exit(0 if ready["repo"] and not ready["lineAlreadyThere"] else 1)
assert ready["repo"] and not ready["lineAlreadyThere"], ready
rows = [{"label": "before", "installed": installed()}]
print(json.dumps(rows[0], ensure_ascii=False), flush=True)
if not skip:
    rows.append(run("first-not-counted"))
if rows[-1].get("exit", 0) == 0:
    rows.append(run("unchanged"))
if rows[-1]["label"] == "unchanged" and rows[-1]["exit"] == 0:
    original = leaf.read_bytes()
    assert marker not in original, "the marker of an earlier run is still in " + str(leaf)
    leaf.write_bytes(original + marker)
    try:
        rows.append(run("leaf"))
    finally:
        now = leaf.read_bytes()
        leaf.write_bytes(now.replace(marker, b"", 1))
counted = {row["label"]: row["installed"] for row in rows}
counted.setdefault("first-not-counted", counted["before"])
if "unchanged" in counted:
    print("unchanged binary equals the first install's:", counted["unchanged"]["sha256"] == counted["first-not-counted"]["sha256"])
if "leaf" in counted:
    print("one-line binary equals the unchanged one:", counted["leaf"]["sha256"] == counted["unchanged"]["sha256"], "| bytes", counted["unchanged"]["bytes"], "->", counted["leaf"]["bytes"])
(out / "measure-install.json").write_text(json.dumps(rows, ensure_ascii=False, indent=1), "utf8")
