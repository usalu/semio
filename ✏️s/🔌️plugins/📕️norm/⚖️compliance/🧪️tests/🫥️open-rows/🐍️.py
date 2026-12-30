#!/usr/bin/env python3
"""🫥️ Language-agnostic rule of the rated utilisation: an open row never reads 0.00 without a computed value, and a utilisation above 0 is always shown (the Rust twin `CheckResult::rated_utilisation` reads the same cases in the compliance unit tests). Usage: python3 -I 🐍️.py"""
import json
import pathlib


def rated(case):
    informative = case["operation"] in ("utilizationThenInformative", "beside")
    if informative:
        return None
    computed, limit = case["computed"], case["limit"]
    if case["operation"] == "minimum":
        utilization = limit / computed if computed else 1000000.0
    else:
        utilization = computed / limit
    if case["status"] in ("info", "notApplicable") or (case["status"] == "unverifiedBasis" and utilization == 0.0):
        return None
    return utilization


cases = json.loads(pathlib.Path(__file__).with_name("🔣️.json").read_text(encoding="utf-8"))["cases"]
for case in cases:
    assert rated(case) == case["rated"], case["id"]
print(json.dumps({"openRowCases": len(cases)}))
