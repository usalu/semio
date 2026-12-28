"""🕳️ For each import of a live test that names a missing file: whether git HEAD has it, whether .gitignore covers it, which stages still hold it and what restores it. Reads only (git ls-tree, log, check-ignore; no git command that changes anything). Writes older-import-gaps.md beside itself."""
import os, posixpath, re, subprocess

LIVE = "/Users/ueli/Documents/semio"
STAGES = os.path.expanduser("~/.local/share/semio")
HERE = os.path.dirname(os.path.abspath(__file__))
F = "🧰️framework/"
L = F + "🛍️products/🦑️repo/🔨️modules/📚️library/"
B = L + "🏗️build/"
P = F + "🔨️modules/🏃️process/"
GAPS = [
    (P + "📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🧪️tests/🏃️runner/🟦️.ts", "./🔣️.json"),
    (L + "⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests/🕸️units/🟦️.ts", "./lane-live.json"),
    (L + "⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests/🕸️units/🟦️.ts", "./lane-live.schema.json"),
    (L + "⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🧪️tests/♻️superseded-progress/🟦️.ts", "./📉"),
    (L + "🎛️commands/🛠️dev/🎮️playground/🧩️demand/🧪️tests/🟦️.ts", "./📸️revision-boundary.json"),
    (L + "🏃️process/🦀️cargo/📸️retained-check/🧪️tests/🟦️.test.ts", "./diagnostic.json"),
    (B + "🏡️resident/🧪️tests/🪞️snapshot-missing-module/🧯️owner-failure.test.ts", "./retry-cases.json"),
    (B + "🕸️graph/📥️load/📌️plan-pin/🧪️tests/🟦️.ts", "./🔣️hold.json"),
    (B + "🕸️graph/📥️load/🧠️admission-memo/🧪️tests/🟦️.ts", "./🔣️lookup.json"),
    (B + "🕸️graph/🚪️admission/🧪️tests/🐘️heavy-ahead/🟦️.ts", "./🔣️.json"),
    (B + "🚀️bootstrap/⌨️cli/🧪️tests/🦀️dependency-recovery/🟦️.ts", "./🐍️python.json"),
    (B + "🧹️cache-gc/🧪️tests/🛡️snapshot-guard/🟦️.ts", "./namespace.json"),
    (L + "🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🧪️tests/🔁️churn/🟦️.ts", "./member-identity.json"),
]


def git(*args):
    return subprocess.run(["git", "-c", "core.quotePath=false", "-C", LIVE, *args], capture_output=True, text=True)


def stages(path):
    return sorted(name for name in os.listdir(STAGES) if os.path.isfile(os.path.join(STAGES, name, "tree", path)))


rows = []
for importer, specifier in GAPS:
    written = specifier
    text = open(os.path.join(LIVE, importer), encoding="utf-8").read() if os.path.isfile(os.path.join(LIVE, importer)) else ""
    full = [found for found in re.findall(r"""["'](%s[^"'\n]*)["']""" % re.escape(specifier), text)]
    if full:
        written = full[0]
    target = posixpath.normpath(posixpath.join(posixpath.dirname(importer), written))
    head = bool(git("ls-tree", "HEAD", "--", target).stdout.strip())
    history = git("log", "--all", "--format=%h %ad %s", "--date=short", "-1", "--", target).stdout.strip()
    ignored = git("check-ignore", "-v", "--no-index", "--", target)
    held = stages(target)
    lines = [line.strip() for line in text.split("\n") if written in line][:1]
    present = os.path.exists(os.path.join(LIVE, target))
    if present:
        fix = "on the live tree now: no restore needed"
    elif head:
        fix = "`git show HEAD:%s` written back to that path" % target
    elif held:
        usable = [name for name in held if "OBSOLETE" not in name and "WITHDRAWN" not in name] or held
        newest = max(usable, key=lambda name: os.path.getmtime(os.path.join(STAGES, name, "tree", target)))
        copies = len({open(os.path.join(STAGES, name, "tree", target), "rb").read() for name in usable})
        fix = "copy `~/.local/share/semio/%s/tree/<path>` (newest copy; %d different version(s) among the stages)" % (newest, copies)
    elif history:
        fix = "`git show <commit>:<path>` from the last commit that had it (%s)" % history.split()[0]
    else:
        fix = "no copy found in git or in any stage: its author has to write it again (or remove the import)"
    rows.append((importer, written, target, present, head, history, ignored.returncode == 0, ignored.stdout.split("\t")[0] if ignored.returncode == 0 else "", held, lines, fix))

out = ["# 🕳️ Imports of live tests that name a missing file", "", "Found by one full scan of the library, process and dev sources on 2026-12-27. Read-only: nothing was restored.", "",
       "| # | missing file | in HEAD | ignored | in stages | on live now |", "|---|---|---|---|---|---|"]
for at, row in enumerate(rows, 1):
    out.append("| %d | `%s` | %s | %s | %d | %s |" % (at, row[2].split("🔨️modules/", 1)[-1], "yes" if row[4] else "no", "yes" if row[6] else "no", len(row[8]), "yes" if row[3] else "no"))
for at, (importer, written, target, present, head, history, ignored, rule, held, lines, fix) in enumerate(rows, 1):
    out += ["", "## %d" % at, "", "- importing test: `%s`" % importer, "- import as written: `%s`%s" % (written, "" if not lines else " — `%s`" % lines[0][:160]), "- missing file: `%s`" % target,
            "- git: %s; last commit touching the path: %s" % ("in HEAD" if head else "not in HEAD", history or "none (never committed)"),
            "- .gitignore: %s" % ("ignored by `%s`" % rule if ignored else "not ignored"), "- stages holding it: %s" % (", ".join("`%s`" % name for name in held[:8]) or "none"), "- restore: %s" % fix]
open(os.path.join(HERE, "older-import-gaps.md"), "w", encoding="utf-8").write("\n".join(out) + "\n")
print("\n".join(out[4:6 + len(rows)]))
