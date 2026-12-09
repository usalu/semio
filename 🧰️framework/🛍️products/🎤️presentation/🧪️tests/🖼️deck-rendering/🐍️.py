#!/usr/bin/env python3
"""🖼️ Oracle of the deck-rendering case: lxml over html5lib reads the markup the mounted deck serialized.

html5lib parses each serialized deck with the HTML5 tree-building algorithm and libxml2 evaluates the committed XPath
queries on the resulting tree; nothing here shares code with jsdom, React or the deck. The committed expectation of every
query is asserted as well.

@see https://lxml.de/xpathxslt.html
@see https://html5lib.readthedocs.io/
@see ./🟦️.ts — the subject that serializes the markup
"""

# region 🔖️Imports
import json

import html5lib

from semio_repo_test import Adapter, Outcome

# endregion 🔖️Imports


# region 🔖️Reference
VECTORS = "shared://🖼️deck-rendering/🔣️.json"


def answer(tree, query):
    """📐️ One query answered on a parsed deck: the size of its node set, or whether it is not empty."""
    found = len(tree.xpath(query["xpath"]))
    return found if query["kind"] == "count" else found > 0


def scenario(ids):
    """🏗️ The handler that reads the serialized decks of the named ids."""

    def handler(ctx):
        decks = {deck["id"]: deck for deck in json.loads(ctx.input_bytes(VECTORS))["decks"]}
        pages = json.loads(ctx.subject_raw_bytes("typescript"))
        projection = {}
        for identifier in ids:
            tree = html5lib.parse("<body>%s</body>" % pages[identifier], treebuilder="lxml", namespaceHTMLElements=False)
            projection[identifier] = {query["id"]: answer(tree, query) for query in decks[identifier]["queries"]}
            for query in decks[identifier]["queries"]:
                if projection[identifier][query["id"]] != query["expected"]:
                    raise AssertionError("%s: %s" % (identifier, query["id"]))
        return Outcome(projection)

    return handler


# endregion 🔖️Reference


# region 🔖️Registration
def adapter():
    """🔮️ Oracle role only: lxml and html5lib judge the markup the TypeScript deck serialized."""
    return (
        Adapter("python")
        .oracle("deck-fits-its-host", scenario(["expanded"]))
        .oracle("flow-slides-stay-interactive", scenario(["flow", "unmatched"]))
        .oracle("intro-morph-dom", scenario(["layered", "morph"]))
        .oracle("morph-text-sizes", scenario(["sizes"]))
    )


# endregion 🔖️Registration
