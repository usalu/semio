"""🧭 Text spans of the values of a JSON document, so that a handcrafted edit of an asset touches only the bytes it means to: `span` finds a value by its dotted path, `children` lists the members of an object or array, `drop` removes one array element with its comma and `retext` replaces a part of a string value."""
import json
import re


def skip(text, at):
    """⏭️ The index after the JSON value that starts at `at`."""
    if text[at] == '"':
        return json.decoder.scanstring(text, at + 1)[1]
    if text[at] in "{[":
        depth, i = 0, at
        while True:
            c = text[i]
            if c == '"':
                i = json.decoder.scanstring(text, i + 1)[1]
                continue
            depth += c in "{[" 
            depth -= c in "}]"
            i += 1
            if depth == 0:
                return i
    return re.compile(r"[^,\]}\s]+").match(text, at).end()


def children(text, at):
    """👶 The (key or index, start, end) of every child of the object or array that starts at `at`."""
    out, i, n = [], at + 1, 0
    while True:
        i = re.compile(r"[\s,]*").match(text, i).end()
        if text[i] in "}]":
            return out
        key = n
        if text[at] == "{":
            key, i = json.decoder.scanstring(text, i + 1)
            i = re.compile(r"\s*:\s*").match(text, i).end()
        end = skip(text, i)
        out.append((key, i, end))
        i, n = end, n + 1


def span(text, path, at=0):
    """🧭 The (start, end) of the value at a dotted path below the value at `at`."""
    end = skip(text, at)
    for step in path.split(".") if path else []:
        key = int(step) if text[at] == "[" else step
        at, end = next((s, e) for k, s, e in children(text, at) if k == key)
    return at, end


def drop(text, start, end):
    """✂️ The text without the array element at (start, end) and the comma that separates it from its neighbour."""
    before = text[:start].rstrip()
    if before.endswith(","):
        return before[:-1] + text[end:]
    after = re.compile(r"\s*,").match(text, end)
    return text[:start] + text[after.end() :].lstrip()


def retext(text, path, old, new, at=0):
    """✍️ The text with `old` replaced by `new` exactly once inside the string value at `path`."""
    s, e = span(text, path, at)
    value = json.loads(text[s:e])
    assert value.count(old) == 1, (path, old)
    return text[:s] + json.dumps(value.replace(old, new), ensure_ascii=False) + text[e:]


def find(text, path, name, at=0):
    """🔎 The (start, end) of the element with the id `name` in the list at `path`."""
    start, _ = span(text, path, at)
    return next((s, e) for _, s, e in children(text, start) if json.loads(text[s:e])["id"] == name)


def put(text, path, literal, at=0):
    """🖊️ The text with the value at `path` replaced by the JSON literal."""
    s, e = span(text, path, at)
    return text[:s] + literal + text[e:]
