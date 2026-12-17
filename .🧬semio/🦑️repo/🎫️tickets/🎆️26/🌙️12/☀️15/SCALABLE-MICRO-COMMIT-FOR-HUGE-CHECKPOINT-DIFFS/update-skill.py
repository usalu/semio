#!/usr/bin/env python3
"""📝️ Replaces the execute section of the micro-commit skill with the digest workflow: update-skill.py SKILL.md SECTION.md"""
import sys

skill, section = sys.argv[1], sys.argv[2]
text = open(skill, encoding="utf8").read()
start, end = text.index("Run **`diff` then `prepare`**."), text.index("## Your reply")
text = text[:start] + open(section, encoding="utf8").read() + text[end:]
for old, new in [
    ("- From **current** `diff` output only; precise;", "- From the **current** `diff` digest (and any drill-down) only; precise;"),
    ("one bullet minimum per area present in the diff. Areas the script checks:", "one bullet minimum per area the digest lists under *areas the bullets must cover*. Areas the script checks:"),
]:
    assert old in text, old
    text = text.replace(old, new)
open(skill, "w", encoding="utf8").write(text)
