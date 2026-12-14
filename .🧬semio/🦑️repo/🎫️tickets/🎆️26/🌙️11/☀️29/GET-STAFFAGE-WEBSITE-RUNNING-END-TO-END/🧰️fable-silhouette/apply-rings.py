"""🧷 Writes the outlines `slivers.ts` found into the `d` of the drawn path shapes they name, as text edits that leave every other byte of the asset: apply-rings.py <asset json> <outlines.jsonl>..."""
import json
import sys

DECODER = json.JSONDecoder()


def skip(text, i):
    """⏭️ Index of the first character at or after i that is not white space."""
    while text[i] in " \t\r\n":
        i += 1
    return i


def span(text, start, path):
    """🔎 Start and end of the value that `path` (keys and list indices) reaches from the value starting at `start`."""
    start = skip(text, start)
    if not path:
        return start, DECODER.raw_decode(text, start)[1]
    i, index = skip(text, start + 1), 0
    while True:
        if text[start] == "{":
            key, i = DECODER.raw_decode(text, i)
            i = skip(text, skip(text, i) + 1)
        else:
            key = index
        if key == path[0]:
            return span(text, i, path[1:])
        i = skip(text, DECODER.raw_decode(text, i)[1])
        if text[i] != ",":
            raise KeyError(path)
        i, index = skip(text, i + 1), index + 1


def main(path, *files):
    text = open(path, encoding="utf-8").read()
    asset = json.loads(text)["asset"]
    rings = {}
    for file in files:
        for line in open(file, encoding="utf-8"):
            row = json.loads(line)
            rings[(row["scale"], row["view"], row["id"])] = row["d"]
    edits = []
    for (scale, view, name), added in rings.items():
        index = next(i for i, s in enumerate(asset["representations"][scale]["geometry"][view]) if s["id"] == name)
        a, b = span(text, 0, ["asset", "representations", scale, "geometry", view, index, "d"])
        edits.append((a, b, json.dumps(added)))
    for a, b, new in sorted(edits, reverse=True):
        text = text[:a] + new + text[b:]
    json.loads(text)
    open(path, "w", encoding="utf-8").write(text)
    print(f"{len(rings)} outlines written")


main(*sys.argv[1:])
