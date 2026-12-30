#!/usr/bin/env python3
"""Replaces string refusals by typed ones from <norm>-refusal-texts.json. Dry run unless --write.
usage: rustB-refusal-apply.py <texts.json> <🧬️schema folder of the norm> [--write]
Row: {"file", "line", "old" | "text", "code"?, "keys", "en", "de", "kind"?: "notApplicable"} or "sites": [{"file", "line"}] instead of file and line.
file is any path suffix that is unique below the folder. Signatures, `use` lines and rows reported as manual stay for hand work."""
import json, os, re, sys

table, root = sys.argv[1], sys.argv[2]
rows = json.load(open(table, encoding="utf-8"))
sources = [os.path.join(d, f) for d, _, fs in os.walk(root) for f in fs if f.endswith(".rs") and "🧪️tests" not in d]
texts, done, manual = {}, 0, []

def quoted(text):
    return '"' + text.replace("\\", "\\\\").replace('"', '\\"') + '"'

def sentence(text):
    holes = [h for h in re.findall(r"(?<!\{)\{([^{}]*)\}(?!\})", text) if h not in ("label", "offers", "unit", "value")]
    if not holes:
        return quoted(text)
    for kept in ("label", "offers", "unit", "value"):
        text = text.replace("{%s}" % kept, "{{%s}}" % kept)
    return f"format!({quoted(text)})"

def curly(text, opening):
    return re.sub(r'"([^"]*)"', lambda found: opening + found.group(1) + ("”" if opening == "“" else "“"), text)

def key(name):
    hole = re.fullmatch(r"\{(\w+)\}", name)
    return hole.group(1) if hole else f'&format!("{name}")' if "{" in name else quoted(name)

for row in rows:
    old = row.get("old", row.get("text"))
    literal = quoted(old)
    for site in row.get("sites", [row]):
        where = f'{site["file"]}:{site.get("line")} "{old[:60]}"'
        found = [p for p in sources if p.endswith("/" + site["file"])]
        if len(found) != 1:
            manual.append(f"{where}: {len(found)} files match")
            continue
        path = found[0]
        text = texts.setdefault(path, open(path, encoding="utf-8").read())
        hits = [m.start() for m in re.finditer(re.escape(literal), text)]
        if not hits:
            manual.append(f"{where}: literal not found")
            continue
        start = min(hits, key=lambda at: abs(text.count("\n", 0, at) + 1 - (site.get("line") or 1)))
        end = start + len(literal)
        before, after = text[:start], text[end:]
        if before.endswith("format!("):
            if not after.startswith(")"):
                manual.append(f"{where}: format! with arguments")
                continue
            before, after = before[:-len("format!(")], after[1:]
        after = re.sub(r"^\.(into|to_string|to_owned)\(\)", "", after)
        if before.endswith("ok_or("):
            before = before[:-len("ok_or(")] + "ok_or_else(|| "
        kind = "not_applicable" if row.get("kind") == "notApplicable" else "new"
        call = f'Refusal::{kind}({quoted(row.get("code", "check.not-asked" if kind == "not_applicable" else "input.invalid"))}, &[{", ".join(key(k) for k in row["keys"])}], {sentence(curly(row["en"], "“"))}, {sentence(curly(row["de"], "„"))})' + (".with_value(value)" if "{value}" in row["en"] else "")
        texts[path] = before + call + after
        done += 1

if "--write" in sys.argv:
    for path, text in texts.items():
        open(path, "w", encoding="utf-8").write(text)
print(f"{'written' if '--write' in sys.argv else 'dry run'}: {done} sites, {len(manual)} by hand")
print("\n".join(manual))
