"""📝 Writes the report of lane fable-people-valid from the runs in the scratch folder: `python3 report.py <scratch folder> <report.md>` reads `v0/<id>.txt` (validation of the catalog before the lane), `proof/summary.txt` and the proof files of `fix.sh`, `landed.txt` and the hand edits in `assets/`, and prints the per-person table, the issue list and what is left. `intro.md` and `left.md` beside this file are taken as written."""
import ast
import glob
import hashlib
import os
import re
import subprocess
import sys

scratch, target = sys.argv[1:3]
here = os.path.dirname(os.path.abspath(__file__))
kinds = re.compile(r"^(SCHEMA|ASSET|PRINT|VOLUMES) (\S+)")


def issues(path):
    """🧾 The issue lines of one validation output."""
    return [line.rstrip("\n") for line in open(path, encoding="utf8") if kinds.match(line)] if os.path.exists(path) else None


def short(lines):
    """🔢 Issue kinds with their count."""
    count = {}
    for line in lines:
        m = kinds.match(line)
        key = m.group(2) if m.group(1) == "VOLUMES" else m.group(1).lower() + " " + m.group(2)
        count[key] = count.get(key, 0) + 1
    return ", ".join(f"{n} {key}" for key, n in sorted(count.items(), key=lambda item: -item[1]))


def read(name):
    path = os.path.join(here, name)
    return open(path, encoding="utf8").read().rstrip() + "\n" if os.path.exists(path) else ""


def digest(path):
    """🔏 The first 16 hex digits of the SHA-256 of a file, or `-`."""
    return hashlib.sha256(open(path, "rb").read()).hexdigest()[:16] if os.path.exists(path) else "-"


def digests():
    """🧮 The table of final live digests: landed candidate (kept in `cand/`), catalog file now, and why they differ if they do."""
    root = here.split("/.🧬semio/")[0]
    rows = ["## Final live digests\n\nSHA-256 (first 16 hex digits) of the landed candidate (kept in `🗑️generated/fable-people-valid/cand/<id>.json`) and of the catalog file when this report was written. `poses lane` means the file is byte for byte the candidate that lane fable-people-poses landed on top (`🧰️fable-people-poses/landing/<id>.json`).\n", "| Asset | Landed | Live | State |", "|---|---|---|---|"]
    for ident in sorted(landed):
        live = digest(os.path.join(root, "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans", ident, "🔣️.json"))
        kept = digest(os.path.join(scratch, "cand", ident + ".json"))
        poses = digest(os.path.join(os.path.dirname(here), "🧰️fable-people-poses", "landing", ident + ".json"))
        state = "as landed" if live == landed[ident][1] == kept else "poses lane" if live == poses else "DIFFERS"
        rows.append(f"| `{ident}` | {landed[ident][1]} | {live} | {state} |")
    return "\n".join(rows) + "\n"


summary = {line.split(" ")[0]: line.rstrip("\n") for line in open(os.path.join(scratch, "proof", "summary.txt"), encoding="utf8")} if os.path.exists(os.path.join(scratch, "proof", "summary.txt")) else {}
landed = {}
if os.path.exists(os.path.join(here, "landed.txt")):
    for line in open(os.path.join(here, "landed.txt"), encoding="utf8"):
        ident, before, after, when = line.split()
        landed[ident] = (before, after, when)
before = {os.path.basename(path)[:-4]: issues(path) for path in sorted(glob.glob(os.path.join(scratch, "v0", "*.txt")))}
out = [read("intro.md")]
valid = [ident for ident, lines in before.items() if not lines]
out.append(f"## Validation of every human asset before the lane\n\n`zsh 🧰️fable-people-valid/validate.sh v0 <77 ids>` (two workers, one grant of 1000 MB each, `r3-validate.ts --file <asset> --volumes`): {len(valid)} VALID, {len(before) - len(valid)} INVALID, {sum(len(lines) for lines in before.values())} issues. Valid before the lane and not touched: {', '.join(valid)}.\n")
out.append("## Per asset\n\nIssues before: count and kinds of the first run. Proof: whole-asset validation of the landed file (`VALID`, issues), check CLI (`✓`/`✗`), silhouette guard of the default pose (rows same / better / worse against the file before, and rows still failing). Digest: first 16 hex of the SHA-256 of the catalog file before and after landing.\n")
out.append("| Asset | Issues before | What changed | Pens and joins | Validation | Check | Silhouette rows | Landed |\n|---|---|---|---|---|---|---|---|")
for ident, lines in before.items():
    if not lines:
        continue
    script = os.path.join(here, "assets", ident.replace("-", "_") + ".py")
    what = (ast.get_docstring(ast.parse(open(script, encoding="utf8").read())) or "").replace("\n", " ") if os.path.exists(script) else "No geometry edit: pens only."
    what = re.sub(r"^\S+\s+", "", what).replace("|", "/")
    line = summary.get(ident, "")
    pens = re.search(r"pens \d+ \((\d+) outline\(s\) set, (\d+) thin", line)
    joins = re.search(r"joins \d+ \((\d+) outline\(s\) set, (\d+) narrow", line)
    proof = re.search(r"validate (\d+): (\d+) issue\(s\) (\S+)", line)
    check = re.search(r"check (\d+) \((\d+) ✓ (\d+) ✗\)", line)
    guard = re.search(r"guard (\d+) \((\d+) same (\d+) better (\d+) worse, (\d+) failing\)", line)
    done = landed.get(ident)
    out.append("| " + " | ".join([
        f"`{ident}`", f"{len(lines)}: {short(lines)}", what,
        (f"{pens.group(1)} pen(s)" if pens else "-") + (f", {joins.group(1)} joined" if joins and joins.group(1) != "0" else ""),
        (f"{proof.group(3)}, {proof.group(2)} issue(s)" if proof else "not proven"),
        (("✓" if check.group(1) == "0" and check.group(3) == "0" else "✗") if check else "-"),
        (f"{guard.group(2)} same, {guard.group(3)} better, {guard.group(4)} worse; {guard.group(5)} failing" if guard else "-"),
        (f"{done[0]} → {done[1]} ({done[2][11:16]})" if done else "not landed"),
    ]) + " |")
out.append("\n" + digests())
out.append(read("left.md"))
out.append("## Every issue of the first run\n\nOne line per issue as the validation printed it (shortened to 330 characters).\n")
for ident, lines in before.items():
    if lines:
        out.append(f"### {ident} ({len(lines)})\n\n" + "\n".join("- " + line[:330].replace("|", "/") for line in lines) + "\n")
open(target, "w", encoding="utf8").write("\n".join(out))
print(f"{target}: {len(before)} assets, {len(summary)} proof lines, {len(landed)} landed")
