"""🐍️ Independent reading of the promotion-cause policy: the same vectors give the same faults and sentences."""

import datetime
import json
import posixpath
import re
import sys
from pathlib import Path

here = Path(__file__).parent
policy = json.loads((here / "🧬️schema" / "🔣️.json").read_text(encoding="utf-8"))["definitions"]["Policy"]["const"]
vectors = json.loads((here / "🧪️vectors.json").read_text(encoding="utf-8"))


def clean(line):
    line = line.split(" / ")[0]
    line = line.replace(vectors["root"] + "/", "")
    line = re.sub(re.escape(vectors["home"]) + r"(?![\w.-])", "~", line, flags=re.ASCII)
    for rule in policy["redact"]:
        flags = re.ASCII | (re.IGNORECASE if "i" in rule.get("flags", "") else 0)
        line = re.sub(rule["pattern"], re.sub(r"\$(\d)", r"\\\1", rule["replace"]), line, flags=flags)
    return re.sub(r"\s+", " ", line).strip()[: policy["errorCharacters"]]


def matched(lines):
    return next(((r["kind"], l) for r in policy["kinds"] for l in lines if re.search(r["pattern"], l)), (None, None))


def fault(case):
    every = [l for l in case["output"].split("\n") if l.strip()]
    lines = [l for l in every if not any(re.search(p, l) for p in policy["drop"])]
    kind, found = matched(lines)
    if found is None:
        found = next((l for l in lines if re.search(r"\b\w*(?:Error|error|panicked|fatal)\b", l, re.ASCII)), None)
    unseen = None
    if found is None:
        kind, unseen = matched([l for l in reversed(every) if re.search(policy["hidden"], l)])
        found = unseen
    stopped = "timeout" if case["expired"] else "killed" if case["code"] is None or case["code"] > 128 else None

    def first(pattern):
        return next((m for l in ([found] if found else []) + lines if (m := re.search(pattern, l))), None)

    location, kernel, missing = first(policy["location"]), first(policy["kernel"]), None
    for rule in policy["missing"]:
        match = re.search(rule["pattern"], found or "") if stopped is None else None
        if match:
            named = match[rule["file"]]
            if rule["from"] and named.startswith("."):
                named = posixpath.normpath(posixpath.join(posixpath.dirname(match[rule["from"]]), named))
            missing = clean(named)
            break
    shown = [l for l in every if not any(re.search(p, l) for p in policy["tail"]["exclude"])][-policy["tail"]["lines"] :]
    result = {
        "kind": stopped or kind or ("error" if found else "exit"),
        "kernel": kernel[1] if kernel else None,
        "at": clean(f"{location[1]}:{location[2]}") if location else None,
        "file": missing,
        "error": clean(found if found is not None else lines[-1] if lines else ""),
        "code": case["code"],
        "tail": [c for c in map(clean, shown) if c],
    }
    if unseen is not None:
        result["same"] = clean(re.sub(policy["volatile"], "#", unseen, flags=re.ASCII))
    return result


def attempts(runs):
    before, counted = None, []
    for run in runs:
        read = fault({**run, "expired": False})
        key = (read["at"], read.get("same", read["error"]), read["code"])
        before = (key, before[1] + 1 if before and before[0] == key else 1)
        counted.append(before[1])
    return counted


def text(language, cause):
    texts = policy["texts"][language]
    since = datetime.datetime.fromtimestamp(cause["sinceMs"] / 1000, datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    error = cause["error"]
    if cause["kind"] == "exit" and error == "" and cause.get("code") is not None:
        last = next((l for l in reversed(cause.get("tail", [])) if re.search(policy["hidden"], l)), None)
        parts = [texts["code"].replace("{code}", str(cause["code"]))]
        if last is not None:
            parts.append(texts["last"].replace("{line}", last if len(last) <= policy["lastLineCharacters"] else last[: policy["lastLineCharacters"] - 1] + "…"))
        error = ", ".join(parts)
    values = {
        "kind": texts["kinds"][cause["kind"]],
        "kernel": texts["kernel"].replace("{kernel}", cause["kernel"]) if cause["kernel"] else "",
        "at": texts["at"].replace("{at}", cause["at"]) if cause["at"] else "",
        "file": cause["file"] or "",
        "error": error,
        "since": since,
        "attempts": str(cause["attempts"]),
    }
    return re.sub(r"\{(\w+)\}", lambda m: values[m[1]], texts["waiting" if cause["kind"] == "waiting" else "line"])


json.dump(
    {"faults": [fault(c) for c in vectors["cases"]], "texts": [{"en": text("en", r["cause"]), "de": text("de", r["cause"])} for r in vectors["texts"]], "history": [attempts(h["runs"]) for h in vectors["history"]]},
    sys.stdout,
    ensure_ascii=False,
)
