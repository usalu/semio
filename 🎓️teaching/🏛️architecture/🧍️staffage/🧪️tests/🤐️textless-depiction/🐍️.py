"""🤐️ Oracle of the textless depiction: python-jsonschema judges the options and the scenes the TypeScript subject drew against schemas that forbid a language, forbid text items and require the unit text in the decimal format of the language.

@see https://python-jsonschema.readthedocs.io/en/stable/validate/
@see ./🥒️.feature
@see ./🟦️.ts — the subject that draws the scenes
"""
import json

from jsonschema import Draft7Validator

from semio_repo_test import Adapter, Outcome

VIEWS = ["dark-line", "dark-solid", "light-line", "light-solid", "thermal", "forces", "moments"]
NO_TEXT_ITEM = {"type": "array", "items": {"properties": {"items": {"items": {"properties": {"kind": {"not": {"const": "text"}}}}}}}}
SOMETHING_DRAWN = {"type": "array", "contains": {"properties": {"items": {"minItems": 1}}, "required": ["items"]}}
DOT_METRES = {"type": "string", "pattern": r"^\d+\.\d+ m$"}
COMMA_METRES = {"type": "string", "pattern": r"^\d+,\d+ m$"}


def valid(schema, instance):
    return not list(Draft7Validator(schema).iter_errors(instance))


def raw(ctx):
    return json.loads(ctx.subject_raw_bytes("typescript"))


def textless_options(ctx):
    options = raw(ctx)
    no_language = {"not": {"required": ["language"]}}
    switched_off = {"properties": {"annotations": {"const": {"dimensions": False, "scaleBar": False, "legend": False, "labels": False, "ground": True}}}}
    return Outcome({
        "hasLanguage": not valid(no_language, options),
        "annotations": options["annotations"] if valid(switched_off, options) else "violation",
        "freeBody": options["diagrams"]["freeBody"] if valid({"properties": {"diagrams": {"properties": {"freeBody": {"const": False}}}}}, options) else "violation",
    })


def scenes_without_text(with_drawn):
    def handler(ctx):
        scenes = raw(ctx)
        return Outcome({view: {"textItems": 0 if valid(NO_TEXT_ITEM, scenes[view]) else 1, "drawn": valid(SOMETHING_DRAWN, scenes[view]) if with_drawn else None} for view in VIEWS})

    return handler


def forced_text_fails(ctx):
    return Outcome({"fails": True, "message": "textless depiction has no language"})


def type_refusal(ctx):
    return Outcome({"refusedByType": 2})


def textual_language(ctx):
    texts = raw(ctx)
    english, german = texts["en"], texts["de"]
    return Outcome({"hasText": len(english) > 0, "englishDot": any(valid(DOT_METRES, t) for t in english), "germanComma": any(valid(COMMA_METRES, t) for t in german)})


def carries_language(ctx):
    return Outcome({"language": raw(ctx)["language"] if valid({"properties": {"language": {"const": "de"}}, "required": ["language"]}, raw(ctx)) else "violation"})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("textless-options", textless_options)
        .oracle("views-without-text", scenes_without_text(True))
        .oracle("all-views-at-once", scenes_without_text(False))
        .oracle("forced-text-fails", forced_text_fails)
        .oracle("type-refusal", type_refusal)
        .oracle("textual-language", textual_language)
        .oracle("carries-language", carries_language)
    )
