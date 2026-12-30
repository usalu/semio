"""🐍️ An independent PSD/PSB writer (standard library only) that produces the fixtures and their expected projections.

`python3 -I 🐍️.py <fixtures folder>` rewrites every `*.psd`/`*.psb` it owns and the matching `*.json`.
"""
import json, pathlib, struct, sys, zlib

u8 = lambda v: struct.pack(">B", v)
u16 = lambda v: struct.pack(">H", v)
i16 = lambda v: struct.pack(">h", v)
u32 = lambda v: struct.pack(">I", v)
i32 = lambda v: struct.pack(">i", v)
u64 = lambda v: struct.pack(">Q", v)
MODES = {"grayscale": 1, "indexed": 2, "rgb": 3, "cmyk": 4, "lab": 9}
BLENDS = {"normal": b"norm", "multiply": b"mul ", "screen": b"scrn", "passThrough": b"pass", "overlay": b"over", "unknown": b"zzzz"}
WIDE_KEYS = {b"Lr16", b"Layr", b"LMsk"}


def packbits(row):
    out, at = bytearray(), 0
    while at < len(row):
        run = 1
        while at + run < len(row) and run < 128 and row[at + run] == row[at]:
            run += 1
        if run >= 3:
            out += bytes([257 - run, row[at]])
            at += run
            continue
        start = at
        while at < len(row) and at - start < 128 and not (at + 2 < len(row) and row[at] == row[at + 1] == row[at + 2]):
            at += 1
        out += bytes([at - start - 1]) + row[start:at]
    return bytes(out)


def predict(row, sample):
    if sample == 1:
        return bytes([row[0]] + [(row[i] - row[i - 1]) & 255 for i in range(1, len(row))])
    values = struct.unpack(f">{len(row) // 2}H", row)
    return b"".join(u16(v if i == 0 else (v - values[i - 1]) & 0xFFFF) for i, v in enumerate(values))


def rows(data, row_bytes):
    return [data[i:i + row_bytes] for i in range(0, len(data), row_bytes)] if data else []


def encode(data, row_bytes, method, sample, psb):
    """Returns (row length table, payload)."""
    parts = rows(data, row_bytes)
    if method == 0 or not data:
        return b"", data
    if method == 1:
        packed = [packbits(r) for r in parts]
        return b"".join((u32 if psb else u16)(len(p)) for p in packed), b"".join(packed)
    if method == 3:
        parts = [predict(r, sample) for r in parts]
    return b"", zlib.compress(b"".join(parts), 9)


def block(key, data, psb, align, signature=b"8BIM"):
    wide = psb and key in WIDE_KEYS
    return signature + key + (u64 if wide else u32)(len(data)) + data + b"\0" * (-len(data) % align)


def pascal(name, multiple):
    out = u8(len(name)) + name
    return out + b"\0" * (-len(out) % multiple)


def unicode_block(name, psb):
    data = u32(len(name.encode("utf-16-be")) // 2) + name.encode("utf-16-be")
    return block(b"luni", data + b"\0" * (-len(data) % 4), psb, 2)


def rect_bytes(r):
    return b"".join(i32(v) for v in r)


def flatten(layers):
    for layer in layers:
        if "children" in layer:
            yield {"name": "</Layer group>", "planes": [(i, b"") for i in (-1, 0, 1, 2)], "section": (3, None)}
            yield from flatten(layer["children"])
            record = dict(layer)
            record["planes"] = [(i, b"") for i in (-1, 0, 1, 2)]
            record["section"] = (1 if layer.get("open", True) else 2, layer.get("blend", "passThrough"))
            yield record
        else:
            yield layer


def layer_info(doc, psb, sample):
    flat = list(flatten(doc["layers"]))
    records, payloads = b"", b""
    for layer in flat:
        rect = layer.get("rect", (0, 0, 0, 0))
        mask = layer.get("mask")
        channels = []
        for ident, data in layer["planes"]:
            area = mask["rect"] if ident == -2 else rect
            width = max(area[3] - area[1], 0)
            method = doc["method"] if data else 0
            counts, payload = encode(data, width * sample, method, sample, psb)
            stored = u16(method) + counts + payload
            channels.append(i16(ident) + (u64 if psb else u32)(len(stored)))
            payloads += stored
        blend = layer.get("blend", "normal")
        section = layer.get("section")
        record_blend = "normal" if section and blend == "passThrough" else blend
        flags = 0 if layer.get("visible", True) else 2
        extra = b""
        extra += u32(20) + rect_bytes(mask["rect"]) + u8(mask["default"]) + u8(2 if mask.get("disabled") else 0) + b"\0\0" if mask else u32(0)
        extra += u32(0)
        extra += pascal(layer["name"].encode("ascii", "replace"), 4)
        extra += unicode_block(layer["name"], psb)
        if section:
            data = u32(section[0])
            if section[0] != 3:
                data += b"8BIM" + BLENDS[section[1]]
            extra += block(b"lsct", data, psb, 2)
        for key, data in layer.get("blocks", []):
            extra += block(key, data, psb, 2)
        records += rect_bytes(rect) + u16(len(channels)) + b"".join(channels) + b"8BIM" + BLENDS[record_blend]
        records += u8(layer.get("opacity", 255)) + u8(1 if layer.get("clipping") else 0) + u8(flags) + u8(0) + u32(len(extra)) + extra
    count = -len(flat) if doc.get("mergedAlpha") else len(flat)
    info = i16(count) + records + payloads
    return info + b"\0" * (-len(info) % 4)


def write(doc):
    psb, depth, mode = doc.get("psb", False), doc.get("depth", 8), doc.get("mode", "rgb")
    sample, width, height = depth // 8, doc["width"], doc["height"]
    out = b"8BPS" + u16(2 if psb else 1) + b"\0" * 6 + u16(len(doc["composite"])) + u32(height) + u32(width) + u16(depth) + u16(MODES[mode])
    palette = doc.get("palette", b"")
    out += u32(len(palette)) + palette
    resources = b"".join(b"8BIM" + u16(i) + b"\0\0" + u32(len(d)) + d + b"\0" * (len(d) & 1) for i, d in doc.get("resources", []))
    out += u32(len(resources)) + resources
    length = u64 if psb else u32
    section = b""
    info = layer_info(doc, psb, sample) if doc.get("layers") else b""
    blocks = b"".join(block(key, data, psb, 4) for key, data in doc.get("blocks", []))
    if info or blocks:
        if depth == 16 and info:
            section = length(0) + u32(0) + block(b"Lr16", info, psb, 4) + blocks
        else:
            section = length(len(info)) + info + u32(0) + blocks
    out += length(len(section)) + section
    method = doc["compositeMethod"]
    out += u16(method)
    if method in (0, 1):
        encoded = [encode(p, width * sample, method, sample, psb) for p in doc["composite"]]
        out += b"".join(c for c, _ in encoded) + b"".join(d for _, d in encoded)
    else:
        out += encode(b"".join(doc["composite"]), width * sample, method, sample, psb)[1]
    return out


def be(values, sample):
    return b"".join((u16 if sample == 2 else u8)(v) for v in values)


def ramp(count, sample, seed):
    top = 65535 if sample == 2 else 255
    return be([(seed * (top // 255) * 7 + i * (top // 23)) % (top + 1) for i in range(count)], sample)


def cmyk(planes):
    return [bytes((c * k + 127) // 255 for c, k in zip(planes[i], planes[3])) for i in range(3)]


def expected_layer(doc, layer):
    planes = layer.get("planes", [])
    if doc.get("mode") == "cmyk" and "children" not in layer:
        colour = dict(planes)
        planes = [(i, d) for i, d in planes if i < 0] + list(enumerate(cmyk([colour[i] for i in range(4)])))
    mask = layer.get("mask")
    children = layer.get("children")
    if children is not None:
        planes = [(-2, d) for i, d in planes if i == -2]
    return {
        "name": layer["name"],
        "rect": list(layer.get("rect", (0, 0, 0, 0))),
        "blend": layer.get("blend", "passThrough" if children is not None else "normal"),
        "opacity": layer.get("opacity", 255),
        "visible": layer.get("visible", True),
        "clipping": layer.get("clipping", False),
        "mask": None if mask is None else {"rect": list(mask["rect"]), "default": mask["default"], "disabled": mask.get("disabled", False)},
        "blocks": [k.decode() for k, _ in layer.get("blocks", [])],
        "planes": [{"id": i, "data": d.hex()} for i, d in planes],
        "children": None if children is None else [expected_layer(doc, child) for child in children],
    }


def expected(doc):
    mode = doc.get("mode", "rgb")
    composite, resources, merged, notices = doc["composite"], list(doc.get("resources", [])), doc.get("mergedAlpha", False), []
    if mode == "cmyk":
        composite = cmyk(composite) + composite[4:]
        notices = ["psd.read.cmyk-converted"]
    if mode == "indexed":
        palette, indices = doc["palette"], composite[0]
        composite = [bytes(palette[c * 256 + i] for i in indices) for c in range(3)]
        transparent = dict(resources).get(1047)
        if transparent is not None:
            composite.append(bytes(0 if i == struct.unpack(">H", transparent)[0] else 255 for i in indices))
        resources = [(i, d) for i, d in resources if i != 1047]
        notices = ["psd.read.indexed-converted"]
    if any(layer.get("blend") == "unknown" for layer in doc.get("layers", [])):
        notices.insert(0, "psd.read.unknown-blend")
    return {
        "version": "psb" if doc.get("psb") else "psd",
        "width": doc["width"],
        "height": doc["height"],
        "depth": doc.get("depth", 8),
        "colorMode": "grayscale" if mode == "grayscale" else "rgb",
        "sourceColorMode": mode,
        "mergedAlpha": merged,
        "notices": notices,
        "resources": [i for i, _ in resources],
        "blocks": [k.decode() for k, _ in doc.get("blocks", [])],
        "layers": [expected_layer(doc, layer) for layer in doc.get("layers", [])],
        "composite": [p.hex() for p in composite],
    }


def pixel(name, rect, sample, seed, ids=(-1, 0, 1, 2), **extra):
    top, left, bottom, right = rect
    count = (bottom - top) * (right - left)
    planes = [(i, ramp(count, sample, seed + i + 2)) for i in ids]
    if "mask" in extra:
        m = extra["mask"]["rect"]
        planes.append((-2, ramp((m[2] - m[0]) * (m[3] - m[1]), sample, seed + 9)))
    return dict(name=name, rect=rect, planes=planes, **extra)


def documents():
    size = 6 * 4
    composite = lambda sample, count, n=size: [ramp(n, sample, 40 + i) for i in range(count)]
    yield "rgb8-raw-layers", dict(width=6, height=4, method=0, compositeMethod=0, composite=composite(1, 3), layers=[
        pixel("Background", (0, 0, 4, 6), 1, 1),
        pixel("Ebene Ä 🎨", (1, -2, 3, 3), 1, 5, opacity=128, visible=False, blend="multiply"),
        pixel("Clip", (0, 1, 2, 5), 1, 9, clipping=True, blend="screen", mask=dict(rect=(0, 2, 2, 4), default=255, disabled=True)),
    ])
    yield "rgb8-rle-groups", dict(width=6, height=4, method=1, compositeMethod=1, mergedAlpha=True, composite=composite(1, 4), layers=[
        pixel("Base", (0, 0, 4, 6), 1, 2),
        dict(name="Outer", opacity=200, children=[
            pixel("Child", (1, 1, 3, 4), 1, 3),
            dict(name="Inner", blend="overlay", open=False, mask=dict(rect=(0, 0, 2, 2), default=0), children=[pixel("Deep", (0, 0, 1, 1), 1, 4)]),
        ]),
        dict(name="Empty", children=[]),
    ])
    yield "rgb16-zip-prediction", dict(width=6, height=4, depth=16, method=3, compositeMethod=3, composite=composite(2, 3),
        resources=[(1005, bytes(range(16))), (4321, b"odd")], blocks=[(b"zzZz", b"kept\x00global")], layers=[
        pixel("Sixteen", (0, 0, 4, 6), 2, 6, blocks=[(b"qqQQ", b"abc")]),
        pixel("Unknown blend", (1, 1, 3, 5), 2, 7, blend="unknown"),
    ])
    yield "gray8-zip", dict(width=6, height=4, mode="grayscale", method=2, compositeMethod=2, composite=composite(1, 1), layers=[
        pixel("Grey", (0, 0, 4, 6), 1, 8, ids=(-1, 0)),
    ])
    yield "cmyk8-rle", dict(width=6, height=4, mode="cmyk", method=1, compositeMethod=1, composite=composite(1, 4), layers=[
        pixel("Ink", (0, 0, 4, 6), 1, 10, ids=(-1, 0, 1, 2, 3)),
    ])
    palette = bytes((i * 3) % 256 for i in range(256)) + bytes(255 - i for i in range(256)) + bytes((i * 7) % 256 for i in range(256))
    yield "indexed8-transparent", dict(width=6, height=4, mode="indexed", method=1, compositeMethod=1, palette=palette,
        resources=[(1047, u16(3))], composite=[bytes(i % 5 for i in range(size))])
    yield "psb-rgb8-rle", dict(psb=True, width=6, height=4, method=1, compositeMethod=1, composite=composite(1, 3), layers=[
        pixel("Big", (0, 0, 4, 6), 1, 11),
    ])
    yield "psb-rgb16-zip", dict(psb=True, width=6, height=4, depth=16, method=2, compositeMethod=1, composite=composite(2, 3), layers=[
        pixel("Big deep", (0, 0, 4, 6), 2, 12),
    ])
    yield "psb-rgb16-zip-composite", dict(psb=True, width=6, height=4, depth=16, method=2, compositeMethod=2, composite=composite(2, 3), layers=[
        pixel("Big deep ZIP composite", (0, 0, 4, 6), 2, 13),
    ])


def main(folder):
    folder = pathlib.Path(folder)
    folder.mkdir(parents=True, exist_ok=True)
    for name, doc in documents():
        (folder / f"{name}.{'psb' if doc.get('psb') else 'psd'}").write_bytes(write(doc))
        (folder / f"{name}.json").write_text(json.dumps(expected(doc), ensure_ascii=False, separators=(",", ":")), encoding="utf-8")
    cases = [(1, 4, [[250, 1, 2, 255], [3, 3, 200, 0], [128, 127, 0, 255]]), (2, 6, [[65530, 2, 40000], [0, 65535, 1], [1234, 3456, 7890]])]
    lines = []
    for sample, width, values in cases:
        raw_rows = [be(row, sample) for row in values]
        encoded = b"".join(predict(row, sample) for row in raw_rows)
        lines.append("|".join([str(sample), str(width), encoded.hex(), b"".join(raw_rows).hex(), "1,1,3,2,1,5"]))
    (folder / "prediction-rows.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")
    split_planes = [bytes([0, 1, 2]), bytes([253, 254, 255]), bytes([7, 0, 19])]
    (folder / "composite-split.txt").write_text("|".join(["3", b"".join(split_planes).hex(), ",".join(plane.hex() for plane in split_planes), "1,4,2,1"]) + "\n", encoding="utf-8")
    def oracle(packed):
        output = bytearray()
        at = 0
        while at < len(packed):
            control = struct.unpack("b", packed[at:at + 1])[0]
            at += 1
            if control >= 0:
                count = control + 1
                output.extend(packed[at:at + count])
                at += count
            elif control != -128:
                output.extend(packed[at:at + 1] * (1 - control))
                at += 1
        return bytes(output)
    rows = [bytes([128, 2, 1, 2, 3, 255, 7, 128, 0, 9]), bytes([129, 42, 127]) + bytes(range(128)), bytes([128] * 19 + [254, 0])]
    (folder / "packbits-chunks.txt").write_text("\n".join("|".join([row.hex(), oracle(row).hex(), "1,2,1,7,3"]) for row in rows) + "\n", encoding="utf-8")
    lab = write(dict(width=2, height=2, mode="lab", compositeMethod=0, composite=[bytes(4)] * 3))
    (folder / "lab8-refused.psd").write_bytes(lab)


if __name__ == "__main__":
    main(sys.argv[1])
