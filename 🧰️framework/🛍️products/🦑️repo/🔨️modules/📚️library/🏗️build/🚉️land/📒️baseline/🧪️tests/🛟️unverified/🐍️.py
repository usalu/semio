#!/usr/bin/env python3
"""🐍️ Independent reading of the unverified baseline rules, written from the documented rules and not from the TypeScript (standard library only): a red whose live measurement did not complete is never evidence against the stage and never a pass; a measurement that did not complete is repeated at most `retries` times while the first attempt used at most the budget; a compiler failure that is an abort nobody on this machine asked for (the refusal `typecheck.compiler.failed` with an abort reason, or a bare abort error) is unverified, never a cancellation or a caused failure. Reads `{classify,typecheck,again,compilerFailure}` on stdin and prints the expected `verdict`, `verdicts` with `outcome`, `asked` with `final`, and `unverified` of every case."""
import json
import re
import sys


def classify(case):
    status, live, names = case["live"]["status"], set(case["live"]["names"]), set(case["names"])
    if status == "unverified":
        return "unverified"
    if status == "unknown":
        return "unknown"
    if status == "passed":
        return "stage-caused"
    if not names:
        return "stage-caused" if live else "live-red"
    return "live-red" if names <= live else "stage-caused"


def typecheck(case):
    left = {}
    for file, answer in case["live"].items():
        if isinstance(answer, list):
            counts = {}
            for row in answer:
                key = (row["code"], row["anchor"])
                counts[key] = counts.get(key, 0) + 1
            left[file] = counts
    verdicts = []
    for row in case["rows"]:
        counts = left.get(row["file"])
        key = (row["code"], row["anchor"])
        if counts is None:
            verdicts.append("unverified" if case["live"].get(row["file"]) == "unverified" else "unknown")
        elif counts.get(key, 0) > 0:
            counts[key] -= 1
            verdicts.append("live-red")
        else:
            verdicts.append("new")
    if any(verdict in ("new", "unknown") for verdict in verdicts):
        outcome = "caused"
    elif "unverified" in verdicts:
        outcome = "unverified"
    else:
        outcome = "passed"
    return {"verdicts": verdicts, "outcome": outcome}


def again(case):
    asked, final = 1, case["answers"][0]
    while final == "unverified" and asked <= case["retries"] and case["firstMilliseconds"] <= case["budgetMilliseconds"] and asked < len(case["answers"]):
        final = case["answers"][asked]
        asked += 1
    return {"asked": asked, "final": final}


def compiler_failure(case):
    failure = case["failure"]
    if case["cancelled"]:
        return False
    if failure["name"] == "AbortError":
        return True
    words = re.findall(r"[a-z]+", failure["reason"].lower())
    return failure["code"] == "failed" and failure["key"] == "typecheck.compiler.failed" and ("abort" in words or "aborted" in words)


document = json.load(sys.stdin)
print(json.dumps({
    "classify": [classify(case) for case in document["classify"]],
    "typecheck": [typecheck(case) for case in document["typecheck"]],
    "again": [again(case) for case in document["again"]],
    "compilerFailure": [compiler_failure(case) for case in document["compilerFailure"]],
}, ensure_ascii=False))
