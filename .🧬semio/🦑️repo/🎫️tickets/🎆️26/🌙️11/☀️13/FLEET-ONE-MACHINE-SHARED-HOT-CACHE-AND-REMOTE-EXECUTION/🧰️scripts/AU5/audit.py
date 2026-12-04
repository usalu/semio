#!/usr/bin/env python3
"""🔎 AU5 read-only audit of the H403 fleet queue against the train log and batch results.

See https://docs.python.org/3/library/json.html and https://docs.python.org/3/library/re.html
"""
import json
import re
from pathlib import Path

T = Path(__file__).resolve().parents[2]
QUEUE = T / "🧰️scripts" / "H403" / "queue.txt"
GEN = T / "🗑️generated" / "H403"
LOG = GEN / "train.log"
OUT = T / "wave-1127" / "result-AU5.md"

SUFFIX = re.compile(r"^(.*?)([a-z]*)$")
DONE_RE = re.compile(r"\bDONE (\S+) rc=(\d+)")
END_RE = re.compile(r"\bEND (\S+) rc=(\d+)")
START_RE = re.compile(r"\bSTART (\S+?):")
BATCH_RE = re.compile(r"^B\d+$")
UNPARSED = []


def read_stage(path):
    p = Path(path) / "stage.json"
    if not p.is_file():
        return None
    try:
        return json.loads(p.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return None


def stage_id(path):
    sj = read_stage(path) if path else None
    return sj.get("id") if isinstance(sj, dict) else None


def batch_members(key):
    f = GEN / f"land-{key}.json"
    text = f.read_text(encoding="utf-8") if f.is_file() else ""
    if not text.strip():
        UNPARSED.append(key)
        return None
    data = None
    for candidate in [text] + [l for l in text.splitlines() if l.startswith("{")][::-1]:
        try:
            data = json.loads(candidate)
            break
        except ValueError:
            continue
    if not isinstance(data, dict):
        UNPARSED.append(key)
        return None
    return {r.get("id") for r in data.get("results", []) if r.get("status") == "landed"}


def suggest(a, queued):
    prefix, suf = SUFFIX.match(a).groups()
    cands = []
    for q in queued:
        qp, qs = SUFFIX.match(q).groups()
        if qp == prefix and qs > suf:
            cands.append((qs, q))
    return min(cands)[1] if cands else "none"


def sccs(nodes, edges):
    index, low, stack, on, out, counter = {}, {}, [], set(), [], [0]

    def strong(v):
        index[v] = low[v] = counter[0]
        counter[0] += 1
        stack.append(v)
        on.add(v)
        for w in edges.get(v, []):
            if w not in index:
                strong(w)
                low[v] = min(low[v], low[w])
            elif w in on:
                low[v] = min(low[v], index[w])
        if low[v] == index[v]:
            comp = []
            while True:
                w = stack.pop()
                on.discard(w)
                comp.append(w)
                if w == v:
                    break
            out.append(comp)

    for v in nodes:
        if v not in index:
            strong(v)
    return out


def main():
    queue = []
    for n, raw in enumerate(QUEUE.read_text(encoding="utf-8").splitlines(), 1):
        parts = raw.split()
        if not parts:
            continue
        qid = parts[0]
        path = parts[1] if len(parts) > 1 else ""
        after = [a for a in parts[2].split(",") if a] if len(parts) > 2 else []
        queue.append((qid, path, after, n))
    queued = {q[0] for q in queue}

    landed, open_starts = set(), {}
    for line in LOG.read_text(encoding="utf-8").splitlines():
        if m := DONE_RE.search(line):
            if m.group(2) == "0":
                landed.add(m.group(1))
            continue
        if m := START_RE.search(line):
            paths = [t for t in line.split() if t.startswith("/")]
            open_starts[m.group(1)] = paths
            continue
        if m := END_RE.search(line):
            key, rc = m.group(1), m.group(2)
            paths = open_starts.pop(key, [])
            if rc != "0":
                continue
            if BATCH_RE.match(key):
                landed.update(batch_members(key) or set())
            else:
                landed.add(key)
                sid = [stage_id(p) for p in paths]
                landed.update(s for s in sid if s)

    inflight = set()
    for key, paths in open_starts.items():
        inflight.add(key)
        inflight.update(s for s in (stage_id(p) for p in paths) if s)

    findings = [f"BATCH-UNPARSED {k} land-{k}.json empty or not JSON" for k in UNPARSED]
    for qid, path, after, n in queue:
        for a in after:
            if a.startswith("HOLD-") or a in queued or a in landed or a in inflight:
                continue
            findings.append(f"DEAD-DEP {qid} (line {n}) after={a} intended={suggest(a, queued)}")

    for qid, path, after, n in queue:
        if not path or not Path(path).is_dir():
            findings.append(f"MISSING-STAGE {qid} (line {n}) path={path} reason=not-a-directory")
        elif read_stage(path) is None:
            findings.append(f"MISSING-STAGE {qid} (line {n}) path={path} reason=no-stage.json")

    seen = {}
    for qid, path, after, n in queue:
        sj = read_stage(path) if path else None
        if isinstance(sj, dict) and sj.get("id") != qid:
            findings.append(f"ID-MISMATCH queue={qid} stage.json={sj.get('id')} path={path}")
        if isinstance(sj, dict) and len(str(sj.get("title", ""))) > 200:
            findings.append(f"TITLE-LONG {qid} len={len(sj['title'])}")
        seen.setdefault(path, []).append(qid)
    for path, ids in seen.items():
        if path and len(ids) > 1:
            findings.append(f"DUPLICATE path={path} ids={','.join(ids)}")

    edges = {qid: [a for a in after if a in queued] for qid, _, after, _ in queue}
    for comp in sccs(sorted(queued), edges):
        if len(comp) > 1 or comp[0] in edges.get(comp[0], []):
            findings.append(f"CYCLE {' -> '.join(sorted(comp))}")

    header = (f"# AU5 audit: {len(queue)} queued, {len(landed)} landed, "
              f"{len(inflight)} in flight, {len(findings)} findings")
    body = [header] + findings
    OUT.write_text("\n".join(body) + "\n", encoding="utf-8")
    print("\n".join(body))


if __name__ == "__main__":
    main()
