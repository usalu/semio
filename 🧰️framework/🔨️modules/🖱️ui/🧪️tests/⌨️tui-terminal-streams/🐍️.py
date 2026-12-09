"""📟️ Oracle of the terminal screen grid: pyte replays every byte stream a child writes into its own screen and shows the rows and the cursor it ends on.

pyte is a Python VT100 and xterm screen emulator with a parser of its own; nothing here reads the Rust screen or the rows the shared cases once recorded.

@see https://pyte.readthedocs.io/en/latest/
@see ./🥒️.feature
@see ../🧫️fixtures/⌨️tui-terminal-streams/🔣️.json
"""

# region 🔖️Imports
import json

import pyte

from semio_repo_test import Adapter, Outcome

# endregion 🔖️Imports


# region 🔖️Reference
CASES = "shared://⌨️tui-terminal-streams/🔣️.json"


def shown(case):
    """📟️ The rows, trailing blanks trimmed, and the cursor of the pyte screen a stream leaves; a case that pins no cursor ends in a pending wrap and shows none."""
    screen = pyte.Screen(case["cols"], case["rows"])
    stream = pyte.ByteStream(screen)
    stream.feed(case["stream"].encode("utf-8"))
    cursor = [screen.cursor.x, screen.cursor.y] if case["cursor"] is not None else None
    return {"rows": [line.rstrip() for line in screen.display], "cursor": cursor}


def screens(ctx):
    """🗺️ The screen pyte shows for every shared stream."""
    return Outcome({case["id"]: shown(case) for case in json.loads(ctx.input_bytes(CASES))["cases"]})


# endregion 🔖️Reference


# region 🔖️Registration
def adapter():
    """🔮️ Oracle role only: pyte is the reference, the Rust screen is judged against it."""
    return Adapter("python").oracle("streams-reproduce-pyte-screens", screens)


# endregion 🔖️Registration
