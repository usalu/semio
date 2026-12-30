"""Exact substitutions for the byte channel's program exports. Usage: python3 step1a.py <tree root>; never the live repo."""
import sys

ROOT = sys.argv[1] + '/🧰️framework/🛍️products/💻️os/'
assert '/.l/raster/' in ROOT, 'refusing a root outside ~/.l/raster'
P = '🔨️modules/🔌️plugin/'
WIT = P + '🧬️schema/📜️reactor.wit'
BRIDGE = P + '⚛️reactor/🧬️wit-bridge/🪢️bridge/🦀️.rs'
MACRO = P + '📣️macros/⚛️wp4-reactor/🦀️.rs'
MOUNT = P + '🪝️mounts/⚛️wp4-reactor/🦀️.rs'
SCALE = '🧪️testing/⚖️scale/🦀️.rs'


def before(file, mark, text, once):
    """Puts `text` at `mark`, after the line's indentation, unless `once` is already in the file."""
    body = open(ROOT + file, encoding='utf-8').read()
    if once in body:
        return
    assert body.count(mark) == 1, (file, mark, body.count(mark))
    at = body.index(mark)
    open(ROOT + file, 'w', encoding='utf-8').write(body[:at] + text + body[at:])


def replace(file, old, new):
    body = open(ROOT + file, encoding='utf-8').read()
    if new in body:
        return
    assert body.count(old) == 1, (file, old, body.count(old))
    open(ROOT + file, 'w', encoding='utf-8').write(body.replace(old, new))
