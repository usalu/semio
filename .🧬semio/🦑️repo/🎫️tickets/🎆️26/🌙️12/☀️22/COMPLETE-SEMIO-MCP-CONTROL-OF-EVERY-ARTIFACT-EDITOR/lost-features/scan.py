#!/usr/bin/env python3
"""🔎️ Finds our work that a tree lost: names and lines we added to final-src or gateway-src (absent from the frozen src
of 22 December) that exist nowhere in the tree. What we added is collected first; the tree and src are then streamed
file by file and only cross candidates off, so no text is kept (under 300 MB).

Usage: scan.py [--scope <folder>]... ; writes 🗑️generated/lost-features/<scope>.json beside the ticket for each scope
(default 🧰️framework). LOST_TREE names the tree to judge (default live-next); LOST_SOURCES the trees whose additions must be
in it (default final-src,gateway-src).
"""
import argparse
import collections
import json
import os
import pathlib
import re

TICKET = pathlib.Path(__file__).resolve().parent.parent
TREES = TICKET.parents[6] / ".cache/native-mcp"
ALL = ("🧰️framework", "✏️s", "🌎️hub")
SKIP = {"target", "node_modules", ".git", ".cache", "dist", "dist-ci", ".🧬semio", "🤖️generated", "🗑️generated", "🧩️catalog"}
KINDS = (".rs", ".ts", ".json", ".wit", ".toml")
MAXIMUM_BYTES = 2_000_000
ITEM = re.compile(r"\b(?:fn|struct|enum|trait|type|const|static|mod|macro_rules!|union)\s+([A-Za-z_]\w{3,})")
VARIANT = re.compile(r"(?:^|[{,]\s*)([A-Z][a-z0-9]+(?:[A-Z]\w*)+)\s*(?=[,({=}]|$)", re.M)
ENUM = re.compile(r"\benum\s+\w+[^{;]*\{((?:[^{}]|\{[^{}]*\})*)\}", re.S)
STRING = re.compile(r'"((?:[^"\\\n]|\\.){3,80})"')
WIT = re.compile(r"^\s*([a-z][a-z0-9-]{2,})\s*:\s*func|^\s*(?:record|variant|enum|interface|resource)\s+([a-z][a-z0-9-]+)", re.M)
WORD = re.compile(r"[A-Za-z_]\w+")
KEBAB = re.compile(r"(?<![a-z0-9])[a-z][a-z0-9]*(?:-[a-z0-9]+)+")


def files(tree, scope):
    root = TREES / tree
    for base, folders, names in os.walk(root / scope):
        folders[:] = [folder for folder in folders if folder not in SKIP]
        for name in names:
            if name.endswith(KINDS) or name.endswith(("🦀️.rs", "🔣️.json")):
                path = os.path.join(base, name)
                if os.path.isfile(path) and os.path.getsize(path) <= MAXIMUM_BYTES:
                    yield os.path.relpath(path, root), path


def read(path):
    with open(path, encoding="utf8", errors="replace") as handle:
        return handle.read()


def names(path, text):
    found = {}
    if path.endswith(".rs"):
        for match in ITEM.finditer(text):
            found[match.group(1)] = "item"
        for block in ENUM.finditer(text):
            for match in VARIANT.finditer(block.group(1)):
                found.setdefault(match.group(1), "variant")
        for match in STRING.finditer(text):
            value = match.group(1)
            if "{" not in value and " " not in value:
                found.setdefault('"' + value, "string")
    elif path.endswith(".wit"):
        for match in WIT.finditer(text):
            found[match.group(1) or match.group(2)] = "wit"
    elif path.endswith(".json"):
        for match in re.finditer(r'"([A-Za-z][\w.\-]{3,60})"\s*:', text):
            found['"' + match.group(1)] = "json-key"
    return found


def cross_off(tree, scope, words, strings, lines):
    for _, path in files(tree, scope):
        text = read(path)
        if words:
            words.difference_update(WORD.findall(text))
            words.difference_update(KEBAB.findall(text))
        if strings:
            strings.difference_update(STRING.findall(text))
        if lines:
            lines.difference_update(line.strip() for line in text.split("\n"))


parser = argparse.ArgumentParser()
parser.add_argument("--scope", action="append")
scopes = parser.parse_args().scope or ["🧰️framework"]
target = os.environ.get("LOST_TREE", "live-next")

candidates, added = {}, {}
for scope in scopes:
    candidates[scope], added[scope] = {}, collections.defaultdict(list)
    for tree in os.environ.get("LOST_SOURCES", "final-src,gateway-src").split(","):
        for name, path in files(tree, scope):
            text = read(path)
            origin = TREES / "src" / name
            before = read(origin) if origin.is_file() and origin.stat().st_size <= MAXIMUM_BYTES else ""
            if text == before:
                continue
            old_lines = {line.strip() for line in before.split("\n")}
            fresh = [line.strip() for line in text.split("\n") if line.strip() not in old_lines]
            if not fresh:
                continue
            old_names = names(name, before)
            for found, kind in names(name, text).items():
                if found not in old_names:
                    entry = candidates[scope].setdefault(found, {"kind": kind, "files": set(), "trees": set()})
                    entry["files"].add(name)
                    entry["trees"].add(tree)
            for line in fresh:
                if len(line) > 30 and not line.startswith(("//", "use ", "#")) and line not in added[scope][name]:
                    added[scope][name].append(line)

every = [found for scope in scopes for found in candidates[scope].items()]
words = {found.lstrip('"') for found, entry in every if entry["kind"] != "string"}
strings = {found.lstrip('"') for found, _ in every}
lines = {line for scope in scopes for kept in added[scope].values() for line in kept}
for scope in ALL:
    cross_off(target, scope, words, strings, lines)
old_words, old_strings = set(words), set(strings)
for scope in scopes:
    cross_off("src", scope, old_words, old_strings, set())

out = TICKET / "🗑️generated/lost-features"
out.mkdir(parents=True, exist_ok=True)
for scope in scopes:
    lost_names = {}
    for found, entry in candidates[scope].items():
        bare = found.lstrip('"')
        absent = bare in strings and (entry["kind"] == "string" or bare in words)
        new = bare in old_strings and (entry["kind"] == "string" or bare in old_words)
        if absent and new:
            lost_names[found] = entry
    lost_lines = {name: [line for line in kept if line in lines] for name, kept in added[scope].items()}
    label = scope.encode("ascii", "ignore").decode() or "scope"
    (out / f"{label}.json").write_text(json.dumps({
        "names": {key: {"kind": value["kind"], "files": sorted(value["files"]), "trees": sorted(value["trees"])} for key, value in sorted(lost_names.items())},
        "lines": {key: value for key, value in sorted(lost_lines.items()) if value},
    }, ensure_ascii=False, indent=1))
    by_file = collections.defaultdict(list)
    for key, value in lost_names.items():
        by_file[min(value["files"])].append(key)
    print(f"{scope}: {len(lost_names)} names in {len(by_file)} files; {sum(1 for value in lost_lines.values() if value)} files with lost lines")
    for name, keys in sorted(by_file.items(), key=lambda row: -len(row[1])):
        print(len(keys), len(lost_lines.get(name, [])), name.replace(scope + "/", ""), " ".join(sorted(keys)[:8]))
