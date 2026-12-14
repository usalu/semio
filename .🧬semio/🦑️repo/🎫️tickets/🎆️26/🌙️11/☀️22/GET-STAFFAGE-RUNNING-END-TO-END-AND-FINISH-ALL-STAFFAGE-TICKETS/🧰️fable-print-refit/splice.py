"""🧵️ A copy of a catalog file in which only the values at the given paths are rewritten and every other byte is kept: the text span of each value is found by scanning the JSON, and the copy is proven to parse to the edited document."""
import json


def _string_end(text, i):
    i += 1
    while text[i] != '"':
        i += 2 if text[i] == "\\" else 1
    return i + 1


def _value_end(text, i):
    if text[i] == '"':
        return _string_end(text, i)
    if text[i] not in "{[":
        while text[i] not in " \n\t\r,]}":
            i += 1
        return i
    depth = 0
    while True:
        c = text[i]
        if c == '"':
            i = _string_end(text, i)
            continue
        if c in "{[":
            depth += 1
        elif c in "}]":
            depth -= 1
            if depth == 0:
                return i + 1
        i += 1


def _skip(text, i):
    while text[i] in " \n\t\r":
        i += 1
    return i


def span_of(text, path):
    """🔎️ The text span of the value at a path of member names and array indices."""
    i = _skip(text, 0)
    for step in path:
        i = _skip(text, i + 1)
        index = 0
        while True:
            if isinstance(step, str):
                end = _string_end(text, i)
                name = json.loads(text[i:end])
                i = _skip(text, _skip(text, end) + 1)
                if name == step:
                    break
            elif index == step:
                break
            i = _skip(text, _value_end(text, i))
            if text[i] != ",":
                raise KeyError(path)
            i = _skip(text, i + 1)
            index += 1
    return i, _value_end(text, i)


def get(doc, path):
    for step in path:
        doc = doc[step]
    return doc


def splice(text, doc, paths):
    """💾️ The text with the values of `doc` at `paths` written in place (indented by one space per level, as the catalog files are); raises unless it parses to `doc`."""
    edits = sorted(((span_of(text, path), path) for path in paths), reverse=True)
    for (start, end), path in edits:
        lead = " " * len(path)
        text = text[:start] + json.dumps(get(doc, path), ensure_ascii=False, indent=1).replace("\n", "\n" + lead) + text[end:]
    if json.loads(text) != doc:
        raise ValueError("the spliced text does not parse to the edited document")
    return text
