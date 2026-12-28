#!/usr/bin/env python3
"""🐍️ Second implementation of the decision which compiled units may not count as fresh in the source copy being built."""

import json
from pathlib import Path


def own_reason(unit, root_changed, mode):
    """🔎️ Why one local unit is stale by itself."""
    inputs = unit["inputs"]
    if unit["unreadable"]:
        return "unreadable"
    if any(row["kind"] == "file" and row["root"] == "other" and row.get("counterpart") != "same" for row in inputs):
        return "input-differs"
    if any(row["kind"] == "embedded" and row["root"] == "other" for row in inputs):
        return "embeds-root"
    if mode == "refresh" and root_changed and any(row["kind"] == "mtime" for row in inputs):
        return "mtime-judged"
    return None


def decide(units, root_changed, mode):
    """🧮️ The stale units with their reasons; before a build the dependents of a stale unit follow."""
    local = [unit for unit in units if unit["local"]]
    stale = {unit["id"]: reason for unit in local if (reason := own_reason(unit, root_changed, mode))}
    while mode == "refresh":
        more = {unit["id"]: "depends-on-stale" for unit in local if unit["id"] not in stale and any(dep in stale for dep in unit["deps"])}
        if not more:
            break
        stale.update(more)
    return stale


def main():
    """🚀️ Checks every shared case."""
    cases = json.loads(Path(__file__).with_name("🔣️.json").read_text(encoding="utf-8"))["cases"]
    for case in cases:
        for mode in ("refresh", "check"):
            assert decide(case["units"], case["rootChanged"], mode) == case[mode], f"{case['id']} {mode}"
    print(f"ok {len(cases)}")


if __name__ == "__main__":
    main()
