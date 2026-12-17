#!/usr/bin/env python3
"""🗜️ Independent model of the staged index digest: a recursive weighted tree search, excerpt ranking with `itertools.groupby` and byte clipping on encoded UTF-8; no shared code with the Bun test or the Rust crate.

usage: 🐍️.py CORPUS.json      (exit 0 when every verdict holds)"""
import itertools, json, re, sys

corpus = json.load(open(sys.argv[1], encoding="utf8"))
failures = []
LIMIT = corpus["constants"]["excerptChurnLimit"]


def tally(changes):
    letters = [c["status"] for c in changes]
    return {"files": len(changes), "added": sum(c["added"] for c in changes), "removed": sum(c["removed"] for c in changes),
            "created": letters.count("A"), "modified": sum(1 for s in letters if s not in "AD"), "deleted": letters.count("D")}


def render_tally(t):
    tail = "".join(" %s%d" % (k, t[n]) for k, n in (("A", "created"), ("M", "modified"), ("D", "deleted")) if t[n])
    return "×%d +%d -%d%s" % (t["files"], t["added"], t["removed"], tail)


def weight(t):
    return t["files"] + t["added"] + t["removed"]


def subtree(changes, prefix):
    return [c for c in changes if c["path"].startswith(prefix + "/")]


def children(changes, prefix):
    depth = prefix.count("/") + 1 if prefix else 0
    return sorted({"/".join(c["path"].split("/")[: depth + 1]) for c in (subtree(changes, prefix) if prefix else changes)})


def tree(changes, limit):
    rows = children(changes, "")
    is_folder = lambda p: bool(subtree(changes, p))
    while True:
        ranked = sorted((p for p in rows if is_folder(p)), key=lambda p: (-weight(tally(subtree(changes, p))), p))
        pick = next((p for p in ranked if len(rows) - 1 + len(children(changes, p)) <= limit), None)
        if pick is None:
            break
        rows = [r for r in rows if r != pick] + children(changes, pick)
    out = []
    for p in sorted(rows):
        folder = is_folder(p)
        members = subtree(changes, p) if folder else [c for c in changes if c["path"] == p]
        out.append("%s%s  %s" % (p, "/" if folder else "", render_tally(tally(members))))
    return out


def klass(c):
    churn, p = c["added"] + c["removed"], c["path"]
    if c["status"] == "D" or c["binary"] or churn == 0 or "🗑️generated/" in p or re.search(r"(\.lock|\.lockb|lock\.json|lock\.yaml)$", p):
        return None
    if "🎫️tickets/" in p and p.endswith(".plan.md"):
        return 0
    if "🎫️tickets/" in p and p.endswith(".md"):
        return 1
    if p.rsplit("/", 1)[-1] in ("SKILL.md", "AGENTS.md", "README.md", "CLAUDE.md") or p.endswith(".feature"):
        return 2
    if "🧬️schema/" in p:
        return 3
    return 4 if churn <= LIMIT else None


def group(p, k):
    folder = p.rsplit("/", 1)[0] if "/" in p else ""
    return folder if k <= 2 else "/".join(folder.split("/")[:4])


def picks(changes, most):
    ranked = sorted(((klass(c), c) for c in changes if klass(c) is not None), key=lambda kc: (kc[0], -(kc[1]["added"] + kc[1]["removed"]), kc[1]["path"]))
    chosen = []
    for _, members in itertools.groupby(sorted(ranked, key=lambda kc: (kc[0], group(kc[1]["path"], kc[0]))), key=lambda kc: (kc[0], group(kc[1]["path"], kc[0]))):
        chosen.append(min(members, key=lambda kc: (-(kc[1]["added"] + kc[1]["removed"]), kc[1]["path"])))
    chosen.sort(key=lambda kc: (kc[0], -(kc[1]["added"] + kc[1]["removed"]), kc[1]["path"]))
    return [c["path"] for _, c in chosen][:most]


def clip(patch, size):
    data = patch.encode("utf8")
    if len(data) <= size:
        return patch, 0
    end = size
    while end > 0 and data[end] & 0xC0 == 0x80:
        end -= 1
    cut = data.rfind(b"\n", 0, end) + 1
    return data[:cut].decode("utf8"), len(data[cut:].decode("utf8").splitlines())


def parse(raw):
    tokens = [t for t in raw.split("\0")]
    status, out, i = {}, [], 0
    while i < len(tokens):
        t = tokens[i]
        i += 1
        if not t:
            continue
        if t.startswith(":"):
            status[tokens[i]] = t.split(" ")[-1][:1] or "M"
            i += 1
            continue
        a, r, p = t.split("\t", 2)
        out.append({"status": status.get(p, "M"), "path": p, "added": int(a) if a.isdigit() else 0, "removed": int(r) if r.isdigit() else 0, "binary": a == "-" and r == "-"})
    return out


AREAS = [
    ("ticket plans", lambda p: "🎫️tickets/" in p and p.endswith(".plan.md")),
    (".agents", lambda p: ".agents" in p and not p.endswith("SKILL.md")),
    ("repo", lambda p: "repo/" in p),
    (".devcontainer", lambda p: ".devcontainer" in p),
    ("product", lambda p: re.search(r"(^|/)(framework|puzzle|compose|cad|ui|mathematical|infinite|elements|coda|reuse|s)/", re.sub(r"^[^A-Za-z0-9_./-]+", "", p)) is not None),
]


def areas(staged):
    significant = [p for p in staged if not (p.endswith("/micro-commit.ts") or p.endswith("/index.test.ts") or p.endswith("SKILL.md"))]
    counts = [[name, sum(1 for p in significant if match(p))] for name, match in AREAS]
    other = sum(1 for p in significant if not any(match(p) for _, match in AREAS))
    return [c for c in counts if c[1]] + ([["other staged paths", other]] if other else [])


for row in corpus["tally"]:
    if tally(row["changes"]) != row["expected"] or render_tally(row["expected"]) != row["rendered"]:
        failures.append("tally %r" % row["rendered"])
for row in corpus["tree"]:
    if tree(row["changes"], row["limit"]) != row["expected"]:
        failures.append("tree %d %r" % (row["limit"], tree(row["changes"], row["limit"])))
for row in corpus["excerpts"]:
    if picks(row["changes"], row["max"]) != row["expected"]:
        failures.append("excerpts %r" % picks(row["changes"], row["max"]))
for row in corpus["clip"]:
    if list(clip(row["patch"], row["bytes"])) != [row["kept"], row["dropped"]]:
        failures.append("clip %r" % row["patch"])
for row in corpus["parse"]:
    if parse(row["raw"]) != row["expected"]:
        failures.append("parse %r" % row["raw"])
for row in corpus["areas"]:
    if areas(row["staged"]) != row["expected"]:
        failures.append("areas %r" % areas(row["staged"]))

print(json.dumps({"failures": failures}, ensure_ascii=False))
sys.exit(1 if failures else 0)
