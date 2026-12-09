"""⚛️ Oracle of the inline Poll decoders: Python's `re` module judges whether a wire has the one canonical shape and its `json` module reads the values that shape carries.

The grammar is written once per shape from the wire format alone, with the numeric range of every typed field; nothing here reads the Rust decoders or the `canonical` flag the fixtures once carried, which is only checked against the grammar.

@see https://docs.python.org/3/library/json.html
@see https://docs.python.org/3/library/re.html
@see ./🥒️.feature
@see ../🧫️fixtures/🥒️wake-and-command-page-poll/🧫️wake-poll.json
"""

# region 🔖️Imports
import json
import re

from semio_repo_test import Adapter, Outcome

# endregion 🔖️Imports


# region 🔖️Reference
WAKE = "shared://🥒️wake-and-command-page-poll/🧫️wake-poll.json"
PAGE = "shared://🥒️wake-and-command-page-poll/🧫️command-page-poll.json"
UINT = r"(?:0|[1-9][0-9]*)"
LIMITS = r"\[(%s(?:,%s){10})\]" % (UINT, UINT)
LIMIT_BOUNDS = [2**32 - 1] * 5 + [2**64 - 1] * 3 + [2**32 - 1] * 3
CURSOR_KEYS = ["owner", "generation", "commandIndex", "commandCount", "instance", "seq", "kind", "pageIndex", "pageCount", "itemCount", "metadata"]
CURSOR_BOUNDS = [2**64 - 1, 2**64 - 1, 2**32 - 1, 2**32 - 1, 2**32 - 1, 2**64 - 1, 255, 2**32 - 1, 2**32 - 1, 2**32 - 1, 2**32 - 1]
PAGE_MAXIMUM_BYTES = 4096
WAKE_SHAPE = re.compile(r'\{"Poll":\{"events":\["wake"\],"command_page":null,"cold_pair_page":null,"limits":' + LIMITS + r"\}\}")
CURSOR = ",".join('"%s":(%s)' % (key, UINT) for key in CURSOR_KEYS)
PAGE_SHAPE = re.compile(r'\{"Poll":\{"events":\[\],"command_page":\[\{' + CURSOR + r"\},\[((?:" + UINT + "(?:," + UINT + r")*)?)\]\],\"cold_pair_page\":null,\"limits\":" + LIMITS + r"\}\}")


def within(values, bounds):
    """📏️ Whether every decimal fits the unsigned range of the field it sits in."""
    return all(int(value) <= bound for value, bound in zip(values, bounds))


def wake(wire):
    """⏰️ The values a canonical Wake Poll carries, or ``None`` when the wire is not canonical."""
    found = WAKE_SHAPE.fullmatch(wire)
    if found is None or not within(found.group(1).split(","), LIMIT_BOUNDS):
        return None
    document = json.loads(wire)["Poll"]
    return {"events": len(document["events"]), "limits": document["limits"], "cursor": None, "page": None}


def command_page(wire):
    """📄️ The values a canonical command-page Poll carries, or ``None`` when the wire is not canonical."""
    found = PAGE_SHAPE.fullmatch(wire)
    if found is None:
        return None
    page = [item for item in found.group(12).split(",") if item != ""]
    if not within(found.groups()[:11], CURSOR_BOUNDS) or len(page) > PAGE_MAXIMUM_BYTES or not within(page, [255] * len(page)) or not within(found.group(13).split(","), LIMIT_BOUNDS):
        return None
    document = json.loads(wire)["Poll"]
    cursor, bytes_ = document["command_page"]
    return {"events": len(document["events"]), "limits": document["limits"], "cursor": cursor, "page": bytes_}


def judged(rows, shape):
    """⚖️ One row to its decoded values and the work a one-unit-per-byte decoder spends; the fixture's own flag may never drift from the grammar."""
    produced = {}
    for row in rows:
        values = shape(row["wire"])
        if (values is not None) != row["canonical"]:
            raise AssertionError("%s: the grammar says canonical=%r, the fixture says %r" % (row["name"], values is not None, row["canonical"]))
        produced[row["name"]] = {"decoded": values is not None, "events": None, "limits": None, "cursor": None, "page": None, "work": None} if values is None else {**values, "decoded": True, "work": len(row["wire"].encode("utf-8")) + 2}
    return produced


def rows(ctx, uri):
    """📥️ The fixture rows."""
    return json.loads(ctx.input_bytes(uri))


def wake_rows(ctx):
    """⏰️ Every wake row."""
    return Outcome(judged(rows(ctx, WAKE), wake))


def command_page_rows(ctx):
    """📄️ Every command-page row."""
    return Outcome(judged(rows(ctx, PAGE), command_page))


def non_canonical(ctx):
    """🚫️ Every row of both fixtures the inline decoders must decline."""
    produced = {}
    for prefix, uri, shape in (("wake", WAKE, wake), ("page", PAGE, command_page)):
        for row in rows(ctx, uri):
            if not row["canonical"]:
                produced["%s:%s" % (prefix, row["name"])] = {"declined": shape(row["wire"]) is None}
    return Outcome(produced)


# endregion 🔖️Reference


# region 🔖️Registration
def adapter():
    """🔮️ Oracle role only: Python's `re` and `json` are the reference, the inline decoders are judged against them."""
    return Adapter("python").oracle("canonical-wake-poll-is-decoded-inline", wake_rows).oracle("canonical-command-page-poll-is-decoded-inline", command_page_rows).oracle("non-canonical-wire-keeps-the-generic-decoder", non_canonical)


# endregion 🔖️Registration
