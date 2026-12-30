#!/usr/bin/env python3
"""🐍️ Independent oracle of the landing merge: its own three-way merge over difflib (no git), the line-beside-a-changed-line rule and the check of the original's digest, judged over the shared fixture."""
import difflib
import hashlib
import json
import os
import re


def lines(text):
    return text.splitlines(keepends=True)


def changes(base, other):
    return [(lo, hi, other[a:b]) for tag, lo, hi, a, b in difflib.SequenceMatcher(None, base, other, autojunk=False).get_opcodes() if tag != "equal"]


def side(base, lo, hi, mine):
    out, at = [], lo
    for start, end, new in mine:
        out += base[at:start] + new
        at = end
    return out + base[at:hi]


def beside(kept, base, changed):
    if not base or len(changed) != len(base) or len(kept) <= len(base) or any(base.count(line) != 1 or kept.count(line) != 1 for line in base):
        return None
    if [line for line in kept if line in base] != base or any(line in base for line in changed) or any(line in changed for line in kept):
        return None
    swap = dict(zip(base, changed))
    return [swap.get(line, line) for line in kept]


with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "🔣️.json"), encoding="utf-8") as handle:
    POLICY = json.load(handle)
IMPORT = re.compile(r"""^\s*(?:(?:import|export)\b[^;"'()=]*?\bfrom\s*(?:"[^"]*"|'[^']*')\s*;?\s*)+$""")
MEMBER = re.compile(r"""^\s*"(?:[^"\\]|\\.)*"\s*:""")


def keys(text):
    def unique(pairs):
        if len({key for key, _ in pairs}) != len(pairs):
            raise ValueError("duplicate")
        return dict(pairs)

    def walk(value, at, found):
        if isinstance(value, dict):
            for key, inner in value.items():
                found.add(at + (key,))
                walk(inner, at + (key,), found)
        elif isinstance(value, list):
            for inner in value:
                name = (inner.get("name") or inner.get("id")) if isinstance(inner, dict) else None
                walk(inner, at + (str(name),), found)
        return found

    try:
        return walk(json.loads(text, object_pairs_hook=unique), (), set())
    except ValueError:
        return None


def unordered(path, places, text, ours, theirs):
    if path.endswith(tuple(POLICY["gates"]["scriptExtensions"])):
        return all(IMPORT.match(line.rstrip("\r\n")) for line in places)
    if not any(path == table or (table.startswith("**/") and path.endswith(table[2:])) for table in POLICY["merge"]["tables"]):
        return False
    found, mine, live = keys(text), keys(ours), keys(theirs)
    return all(MEMBER.match(line) for line in places) and None not in (found, mine, live) and found == mine | live


def merge(path, base, ours, theirs, asked):
    texts = [base, ours, theirs]
    unended = sum(not text.endswith("\n") for text in texts)
    tail = "" if unended != 3 else ("\r\n" if "\r\n" in ours else "\n")
    base, ours, theirs = (lines(text + tail) for text in texts)
    every = sorted([(c, 0) for c in changes(base, ours)] + [(c, 1) for c in changes(base, theirs)], key=lambda row: (row[0][0], row[0][1]))
    clusters = []
    for change, owner in every:
        if clusters and change[0] <= clusters[-1][1]:
            clusters[-1][1] = max(clusters[-1][1], change[1])
            clusters[-1][2][owner].append(change)
        else:
            clusters.append([change[0], change[1], [[], []]])
            clusters[-1][2][owner].append(change)
    out, at, resolved, places = [], 0, False, []
    for lo, hi, (mine, live) in clusters:
        out += base[at:lo]
        at = hi
        o, t, b = side(base, lo, hi, mine), side(base, lo, hi, live), base[lo:hi]
        if not live or t == b or o == t:
            out += o
        elif not mine or o == b:
            out += t
        else:
            both = beside(t, b, o)
            both = beside(o, b, t) if both is None else both
            if both is None or unended not in (0, 3):
                return "conflict", None
            out += both
            places += o + b + t
            resolved = True
    text = "".join(out + base[at:])
    text = text[: len(text) - len(tail)]
    if resolved and path.endswith(".json"):
        try:
            json.loads(text)
        except ValueError:
            return "conflict", None
    if resolved and not asked and not unordered(path, places, text, texts[1], texts[2]):
        return "conflict", None
    return ("beside" if resolved else "merged"), text


def judge(case):
    digest = hashlib.sha256(case["base"].encode()).hexdigest()
    stored = {"present": case["base"], "wrong": case["base"] + "other\n", "missing": None}[case["original"]]
    if stored is None or hashlib.sha256(stored.encode()).hexdigest() != digest:
        return {"verdict": "original"}
    verdict, content = merge(case["path"], stored, case["ours"], case["theirs"], case.get("asked", False))
    return {"verdict": verdict} if content is None else {"verdict": verdict, "content": content}


with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🔣️.json"), encoding="utf-8") as handle:
    print(json.dumps([judge(case) for case in json.load(handle)["cases"]], ensure_ascii=False))
