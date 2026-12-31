#!/usr/bin/env python3
"""🐍️ Independent oracle of the allocated bytes of the partition census. It shares no code with `../🟦️.ts`: it reads the language-neutral vectors and prints, per case, the figures of its own model with the standard library only.

usage: python3 -I 🐍️blocks.py <vectors.json>"""
import json
import sys


def held(size, blocks, platform):
    if platform != "win32" and blocks is not None:
        return blocks * 512
    return (size + 4095) // 4096 * 4096


def census(case):
    holders = {}
    for row in case["files"]:
        parts = row["path"].split("/")
        key = "/".join(parts[:max(1, len(parts) - 1)])
        holders[key] = holders.get(key, 0) + held(row["size"], row["blocks"], case["platform"])
    top = sorted(holders.items(), key=lambda item: (-item[1], item[0]))
    return {"bytes": sum(row["size"] for row in case["files"]), "allocatedBytes": sum(holders.values()), "top": [{"path": path, "allocatedBytes": bytes_} for path, bytes_ in top]}


with open(sys.argv[1], encoding="utf8") as handle:
    for one in json.load(handle)["cases"]:
        print(json.dumps(census(one)))
