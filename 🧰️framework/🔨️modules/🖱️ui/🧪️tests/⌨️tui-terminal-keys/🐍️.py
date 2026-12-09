"""⌨️ Oracle of the terminal key bytes: the ncurses terminfo entry xterm-256color, compiled by `tic -x` and printed by `infocmp -x -1`, names the bytes a child reads for every key.

The pinned source of the entry lives beside the cases; ncurses itself compiles and prints it, so the answer never comes from the Rust encoder or from the host's own, possibly older, terminfo database.

@see https://invisible-island.net/ncurses/man/terminfo.5.html
@see ./🥒️.feature
@see ../🧫️fixtures/⌨️tui-terminal-keys/🖥️xterm-256color.txt
"""

# region 🔖️Imports
import json
import os
import re
import subprocess

from semio_repo_test import Adapter, Outcome

# endregion 🔖️Imports


# region 🔖️Reference
CASES = "shared://⌨️tui-terminal-keys/🔣️.json"
SOURCE = "shared://⌨️tui-terminal-keys/🖥️xterm-256color.txt"
NAMED = {"E": 0x1B, "e": 0x1B, "n": 0x0A, "l": 0x0A, "r": 0x0D, "t": 0x09, "b": 0x08, "f": 0x0C, "s": 0x20, "\\": 0x5C, "^": 0x5E, ",": 0x2C, ":": 0x3A}


def spelled(text):
    """🔤️ The bytes of a terminfo string capability: `\\E`, `\\n`-style escapes, octal `\\nnn` and `^X` control characters."""
    out = bytearray()
    at = 0
    while at < len(text):
        ch = text[at]
        if ch == "\\":
            octal = re.match(r"[0-7]{3}", text[at + 1 :])
            if octal:
                out.append(int(octal.group(), 8))
                at += 4
            else:
                out.append(NAMED[text[at + 1]])
                at += 2
        elif ch == "^":
            out.append(0x7F if text[at + 1] == "?" else ord(text[at + 1]) & 0x1F)
            at += 2
        else:
            out.extend(ch.encode("utf-8"))
            at += 1
    return bytes(out)


def database(ctx):
    """📖️ The key strings of the pinned entry, compiled by `tic -x` into a private database and printed back by `infocmp -x -1`."""
    source = os.path.join(ctx.work_dir, "xterm-256color.txt")
    root = os.path.join(ctx.work_dir, "terminfo")
    os.makedirs(root, exist_ok=True)
    with open(source, "wb") as handle:
        handle.write(ctx.input_bytes(SOURCE))
    subprocess.run(["tic", "-x", "-o", root, source], check=True, capture_output=True)
    printed = subprocess.run(["infocmp", "-x", "-1", "xterm-256color"], check=True, capture_output=True, text=True, env={**os.environ, "TERMINFO": root}).stdout
    entries = {}
    for line in printed.splitlines():
        found = re.match(r"^\t([A-Za-z0-9]+)=(.*),$", line)
        if found:
            entries[found.group(1)] = spelled(found.group(2))
    return entries


def keys(ctx):
    """🗝️ The terminfo bytes of every capability the shared cases name."""
    entries = database(ctx)
    cases = json.loads(ctx.input_bytes(CASES))["cases"]
    return Outcome({case["capability"]: list(entries[case["capability"]]) for case in cases})


# endregion 🔖️Reference


# region 🔖️Registration
def adapter():
    """🔮️ Oracle role only: ncurses terminfo is the reference, the Rust encoder is judged against it."""
    return Adapter("python").oracle("keys-encode-to-terminfo-bytes", keys)


# endregion 🔖️Registration
