"""🐮 Hand fix of the depth order of the dairy cow's front view, edited in place as text so that every other byte of the asset stays: seen from the front the croup patch lies behind the whole trunk and the chest patch behind the forelimbs and the neck, but both were drawn on top of them (a dark ring over the head and two dark hooks beside the muzzle). At 1:50 and 1:100 the croup patch `patch-rump` gets z 2.99 (under the trunk masses at 3) and the chest patch `patch-chest` z 3.1 (over the trunk, under the forelimbs at 3.25 and the neck at 3.3). No outline changes. usage: cow-front.py <asset json>"""
import json
import sys

DECODER = json.JSONDecoder()
ORDER = {"patch-rump": 2.99, "patch-chest": 3.1}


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


def main(path):
    text = open(path, encoding="utf-8").read()
    asset = json.loads(text)["asset"]
    edits = []
    for scale in ("50", "100"):
        for index, shape in enumerate(asset["representations"][scale]["geometry"]["front"]):
            if shape["id"] in ORDER and shape["z"] != ORDER[shape["id"]]:
                a, b = span(text, 0, ["asset", "representations", scale, "geometry", "front", index, "z"])
                edits.append((a, b, json.dumps(ORDER[shape["id"]])))
                print(f"1:{scale} front {shape['id']}: z {shape['z']} -> {ORDER[shape['id']]}")
    for a, b, new in sorted(edits, reverse=True):
        text = text[:a] + new + text[b:]
    json.loads(text)
    open(path, "w", encoding="utf-8").write(text)
    print(f"{len(edits)} edits, {len(text)} characters")


main(sys.argv[1])
