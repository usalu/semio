"""🗜️ Oracle adapter of the schema-layout case: the indented layout is `json.dumps(indent=2)` of the CPython json library, the compact layout is rebuilt from `json.dumps` with compact separators, and DeepDiff decides that the parsed text still holds the document.

@see https://docs.python.org/3/library/json.html
@see https://zepworks.com/deepdiff/current/diff.html
@see ./🥒️.feature
"""
import hashlib
import json

from deepdiff import DeepDiff

from semio_repo_test import Adapter, Outcome

VECTORS = "shared://🗜️schema-layout/🔣️.json"
LIMIT_LINES = 1500


def inline(value):
    return json.dumps(value, ensure_ascii=False, separators=(",", ":"))


def indented(document):
    return json.dumps(document, indent=2, ensure_ascii=False) + "\n"


def compact(document):
    rows = []
    for key, value in document.items():
        if key in ("$defs", "definitions") and isinstance(value, dict):
            members = ",\n".join("    %s:%s" % (inline(name), inline(node)) for name, node in value.items())
            rows.append("  %s:{\n%s\n  }" % (inline(key), members))
        else:
            rows.append("  %s:%s" % (inline(key), inline(value)))
    return "{\n" + ",\n".join(rows) + "\n}\n"


def render(document, original):
    already = original == compact(json.loads(original))
    return compact(document) if already or len(indented(document).split("\n")) > LIMIT_LINES else indented(document)


def generated(title, count):
    return {"$schema": "http://json-schema.org/draft-07/schema#", "title": title, "type": "object", "properties": {"p%d" % at: {"type": "number"} for at in range(count)}}


def summary(text, document, original):
    again = render(json.loads(text), text)
    return {"lines": len(text.split("\n")), "sha256": hashlib.sha256(text.encode("utf-8")).hexdigest(), "valueEqual": not DeepDiff(json.loads(text), document), "stable": again == text, "original": original == text}


def vectors(ctx):
    return json.loads(ctx.input_bytes(VECTORS))


def rows(ctx, layout):
    produced = {}
    for row in vectors(ctx)["cases"]:
        if row["layout"] != layout:
            continue
        text = render(row["document"], row["original"])
        produced[row["id"]] = {"text": text, "matchesExpected": text == row["expected"], **summary(text, row["document"], row["original"])}
    return produced


def short_document(ctx):
    return Outcome(rows(ctx, "indent"))


def long_document(ctx):
    document = generated("Large", LIMIT_LINES)
    original = indented(document)
    return Outcome({"text": summary(render(document, original), document, original)})


def compact_original(ctx):
    return Outcome(rows(ctx, "compact"))


def at_the_limit(ctx):
    document = generated("Edge", (LIMIT_LINES - 8) // 4)
    original = indented(document)
    return Outcome({"text": summary(render(document, original), document, original), "indentedLines": len(original.split("\n"))})


def idempotent(ctx):
    large = generated("Large", LIMIT_LINES)
    edge = generated("Edge", (LIMIT_LINES - 8) // 4)
    texts = [(row["id"], row["expected"]) for row in vectors(ctx)["cases"]] + [("large", render(large, indented(large))), ("edge", render(edge, indented(edge)))]
    return Outcome({name: render(json.loads(text), text) == text for name, text in texts})


def limit(ctx):
    return Outcome({"limitLines": vectors(ctx)["limitLines"], "model": LIMIT_LINES})


def adapter():
    return (
        Adapter("python")
        .oracle("short-document-is-indented", short_document)
        .oracle("long-document-is-compact", long_document)
        .oracle("compact-original-stays-compact", compact_original)
        .oracle("document-at-the-limit-stays-indented", at_the_limit)
        .oracle("rendering-is-idempotent", idempotent)
        .oracle("limit-is-the-limit-of-the-model", limit)
    )
