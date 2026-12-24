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
    line = line.replace(vectors["root"] + "/", "").replace(vectors["home"], "~")
    for rule in policy["redact"]:
        line = re.sub(rule["pattern"], re.sub(r"\$(\d)", r"\\\1", rule["replace"]), line, flags=re.ASCII)
    return re.sub(r"\s+", " ", line).strip()[: policy["errorCharacters"]]


def fault(case):
    lines = [l for l in case["output"].split("\n") if l.strip() and not any(re.search(p, l) for p in policy["drop"])]
    kind, found = next(((r["kind"], l) for r in policy["kinds"] for l in lines if re.search(r["pattern"], l)), (None, None))
    if found is None:
        found = next((l for l in lines if re.search(r"\b\w*(?:Error|error|panicked|fatal)\b", l, re.ASCII)), None)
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
    return {
        "kind": stopped or kind or ("error" if found else "exit"),
        "kernel": kernel[1] if kernel else None,
        "at": clean(f"{location[1]}:{location[2]}") if location else None,
        "file": missing,
        "error": clean(found if found is not None else lines[-1] if lines else ""),
    }


def text(language, cause):
    texts = policy["texts"][language]
    since = datetime.datetime.fromtimestamp(cause["sinceMs"] / 1000, datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    values = {
        "kind": texts["kinds"][cause["kind"]],
        "kernel": texts["kernel"].replace("{kernel}", cause["kernel"]) if cause["kernel"] else "",
        "at": texts["at"].replace("{at}", cause["at"]) if cause["at"] else "",
        "file": cause["file"] or "",
        "error": cause["error"],
        "since": since,
        "attempts": str(cause["attempts"]),
    }
    return re.sub(r"\{(\w+)\}", lambda m: values[m[1]], texts["waiting" if cause["kind"] == "waiting" else "line"])


json.dump(
    {"faults": [fault(c) for c in vectors["cases"]], "texts": [{"en": text("en", r["cause"]), "de": text("de", r["cause"])} for r in vectors["texts"]]},
    sys.stdout,
    ensure_ascii=False,
)
