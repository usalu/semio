"""🗣️ Independent oracle of the language protocol: reads only the protocol document and the shared vectors, and answers the choice of every row and the subtag of every locale value with the Python standard library.

@see https://docs.python.org/3/library/re.html#re.split
@see ../../../../../🔨️modules/⚙️runtime/🗣️language/🔣️.json
"""

import json
import os
import re

from semio_repo_test import Adapter, Outcome

VECTORS = "🧰️framework/🔨️modules/⚙️runtime/🗣️language/🧪️tests/🔣️.json"
PROTOCOL = "🧰️framework/🔨️modules/⚙️runtime/🗣️language/🔣️.json"


def documents(ctx):
    """📖️ The protocol and the vectors of the repository."""
    with open(os.path.join(ctx.repo_root, PROTOCOL), encoding="utf8") as handle:
        protocol = json.load(handle)
    with open(os.path.join(ctx.repo_root, VECTORS), encoding="utf8") as handle:
        return protocol, json.load(handle)


def subtag(protocol, value):
    """🔤️ The language subtag of a locale, `None` for neutral or empty values."""
    tag = re.split("[" + re.escape(protocol["subtagSeparators"]) + "]", value.strip().lower())[0]
    return None if tag == "" or tag in protocol["neutralTags"] else tag


def flag(protocol, args):
    """🏳️ The last flag value before the arguments end, `None` when absent."""
    head = args[: args.index(protocol["argumentsEnd"])] if protocol["argumentsEnd"] in args else args
    found, index = None, 0
    while index < len(head):
        if head[index] == protocol["flag"]:
            found = head[index + 1] if index + 1 < len(head) else ""
            index += 1
        elif head[index].startswith(protocol["flag"] + "="):
            found = head[index][len(protocol["flag"]) + 1 :]
        index += 1
    return found


def choose(protocol, languages, args, environment, system):
    """⚖️ The protocol order: flag, explicit variable, preference list, first non-empty locale variable, operating system list."""
    given = flag(protocol, args)
    if given is not None:
        return {"language": given, "source": protocol["flag"]} if given in languages else {"refusal": "flag"}
    explicit = environment.get(protocol["explicitVariable"], "")
    if explicit != "":
        tag = subtag(protocol, explicit)
        return {"language": tag, "source": protocol["explicitVariable"]} if tag in languages else {"refusal": "variable"}
    for entry in environment.get(protocol["preferenceListVariable"], "").split(protocol["preferenceListSeparator"]):
        if subtag(protocol, entry) in languages:
            return {"language": subtag(protocol, entry), "source": protocol["preferenceListVariable"]}
    named = next((name for name in protocol["environmentOrder"] if environment.get(name, "") != ""), None)
    if named is not None and subtag(protocol, environment[named]) in languages:
        return {"language": subtag(protocol, environment[named]), "source": named}
    for entry in system:
        if subtag(protocol, entry) in languages:
            return {"language": subtag(protocol, entry), "source": "os"}
    return {"refusal": "none"}


def rows(ctx):
    """🧮️ The choice of every resolution row."""
    protocol, vectors = documents(ctx)
    return Outcome({"rows": [{"name": row["name"], "choice": choose(protocol, vectors["languages"], row["args"], row["environment"], row["os"])} for row in vectors["resolve"]]})


def subtags(ctx):
    """🔤️ The language of every tag and neutral value."""
    protocol, vectors = documents(ctx)
    return Outcome({
        "tags": [{"value": value, "language": subtag(protocol, value) or ""} for value, _ in vectors["tags"]],
        "neutral": [{"value": value, "language": subtag(protocol, value) or ""} for value in vectors["neutral"]],
    })


def adapter():
    """🔮️ Oracle role only: the Go launcher is the subject of every scenario of this case."""
    return Adapter("python").oracle("rows-resolve-or-refuse-as-the-reference-does", rows).oracle("subtags-agree-with-the-reference", subtags)
