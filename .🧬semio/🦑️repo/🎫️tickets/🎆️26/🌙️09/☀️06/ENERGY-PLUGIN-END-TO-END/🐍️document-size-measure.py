"""🐍️ Independent Energy document pack encoder: sizes of the committed examples and of a generated office building against the document limits."""
import json, struct, sys, zlib, pathlib, copy

ROOT = pathlib.Path(__file__).resolve()
while not (ROOT / "✏️s").is_dir():
    ROOT = ROOT.parent
ANY = ROOT / "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any"
FIXTURES = ANY / "🧪️tests/🧫️fixtures"
MEMBER_LIMIT, SNAPSHOT_LIMIT, DOCUMENT_LIMIT = 262_144, 131_072, 8_388_608 - 32


def varint(n):
    out = bytearray()
    while True:
        byte = n & 0x7F
        n >>= 7
        out.append(byte | (0x80 if n else 0))
        if not n:
            return bytes(out)


def interned(value, counts):
    if isinstance(value, str):
        counts[value] = counts.get(value, 0) + 1
    elif isinstance(value, list):
        for item in value:
            interned(item, counts)
    elif isinstance(value, dict):
        for item in value.values():
            interned(item, counts)


def inline(text):
    data = text.encode()
    return b"\x07" + varint(len(data)) + data


def dsl(value, symbols, out):
    if value is None:
        out.append(0x12)
    elif value is True or value is False:
        out.append(0x02 if value else 0x01)
    elif isinstance(value, int):
        if value >= 0:
            out.append(0x04)
            out += varint(value)
        else:
            out.append(0x03)
            out += varint((value << 1) ^ (value >> 63))
    elif isinstance(value, float):
        out.append(0x05)
        out += struct.pack("<d", value)
    elif isinstance(value, str):
        if value in symbols:
            out.append(0x06)
            out += varint(symbols[value])
        else:
            out += inline(value)
    elif isinstance(value, list):
        out.append(0x0C)
        out += varint(len(value))
        for item in value:
            dsl(item, symbols, out)
    else:
        out.append(0x10)
        out += varint(len(value))
        for key, item in value.items():
            out += inline(key)
            dsl(item, symbols, out)


def body(document):
    counts = {}
    interned(document, counts)
    names = sorted((s for s, c in counts.items() if len(s.encode()) <= 128 or c >= 2), key=str.encode)
    out = bytearray(b"\x01\x01\x11")
    dsl(document, {s: i for i, s in enumerate(names)}, out)
    table = bytearray(varint(len(names)))
    for name in names:
        table += varint(len(name.encode())) + name.encode()
    return bytes(table), bytes(out)


def deflate(raw):
    """🗜️ Port of `semio_framework_deflate::deflate`: one fixed-Huffman block, greedy hash chain."""
    lbase = [3,4,5,6,7,8,9,10,11,13,15,17,19,23,27,31,35,43,51,59,67,83,99,115,131,163,195,227,258]
    lextra = [0,0,0,0,0,0,0,0,1,1,1,1,2,2,2,2,3,3,3,3,4,4,4,4,5,5,5,5,0]
    dbase = [1,2,3,4,5,7,9,13,17,25,33,49,65,97,129,193,257,385,513,769,1025,1537,2049,3073,4097,6145,8193,12289,16385,24577]
    dextra = [0,0,0,0,1,1,2,2,3,3,4,4,5,5,6,6,7,7,8,8,9,9,10,10,11,11,12,12,13,13]
    def code(sym):
        if sym < 144: c, n = 0x30 + sym, 8
        elif sym < 256: c, n = 0x190 + sym - 144, 9
        elif sym < 280: c, n = sym - 256, 7
        else: c, n = 0xC0 + sym - 280, 8
        return int(format(c, f"0{n}b")[::-1], 2), n
    literal = [code(s) for s in range(288)]
    length_index = [0] * 259
    for i, base in enumerate(lbase):
        for v in range(base, 259):
            length_index[v] = i
    acc, bits, out = 0, 0, bytearray()
    def put(value, count):
        nonlocal acc, bits
        acc |= value << bits
        bits += count
        while bits >= 8:
            out.append(acc & 255)
            acc >>= 8
            bits -= 8
    put(1, 1)
    put(1, 2)
    size = len(raw)
    head, prev = [-1] * 32768, [-1] * size
    def insert(p):
        if p + 3 <= size:
            h = (((raw[p] | raw[p+1] << 8 | raw[p+2] << 16) * 2654435761) & 0xFFFFFFFF) >> 17
            prev[p] = head[h]
            head[h] = p
    i = misses = skip = 0
    while i < size:
        best = dist = 0
        skipping = skip > 0
        if not skipping and i + 3 <= size:
            h = (((raw[i] | raw[i+1] << 8 | raw[i+2] << 16) * 2654435761) & 0xFFFFFFFF) >> 17
            candidate, chain = head[h], 0
            while candidate >= 0 and chain < 4:
                if i - candidate > 32768:
                    break
                most, n = min(size - i, 258), 0
                while n < most and raw[candidate + n] == raw[i + n]:
                    n += 1
                if n > best:
                    best, dist = n, i - candidate
                if best >= 8:
                    break
                candidate, chain = prev[candidate], chain + 1
        if best >= 3:
            li = length_index[best]
            put(*literal[257 + li])
            put(best - lbase[li], lextra[li])
            di = max(k for k in range(30) if dbase[k] <= dist)
            put(int(format(di, "05b")[::-1], 2), 5)
            put(dist - dbase[di], dextra[di])
            misses = skip = 0
            end = i + best
            inserted = i + 1 if best > 4 else end
            while i < end:
                if i < inserted:
                    insert(i)
                i += 1
        else:
            put(*literal[raw[i]])
            misses += 1
            if skipping:
                skip -= 1
            else:
                insert(i)
                skip = misses >> 6
            i += 1
    put(*literal[256])
    if bits:
        out.append(acc & 255)
    return bytes(out)


def segment(payload, check=True):
    stored = deflate(payload)
    if check:
        assert zlib.decompress(stored, -15) == payload
    return 2 + len(varint(len(stored))) + len(varint(len(payload))) + len(stored) + 4


def document_of(model):
    return {"schema": "energy.model", "model": model, "referencedModel": None, "weatherLink": None}


def pack_size(model):
    """📦️ Byte length of the `energy.model.pack v1` file: semio header, SPK header, symbols, document frames, manifest, end, footer."""
    table, data = body(document_of(model))
    frames = [data[i:i + 1048576] for i in range(0, len(data), 1048576)]
    total = 32 + 32 + segment(table) + sum(segment(f) for f in frames) + 75 + 7 + 84
    return total, len(table) + len(data)


def self_check():
    path = ROOT / "🧰️framework/🛍️products/💻️os/🧪️tests/🧫️fixtures/🎒️pack-dynamic-integer-v1/🔣️.json"
    def value(node):
        (kind, held), = node.items()
        if kind in ("uint", "int"): return int(held)
        if kind == "f64LeHex": return struct.unpack("<d", bytes.fromhex(held))[0]
        if kind == "list": return [value(n) for n in held]
        if kind == "map": return {k: value(v) for k, v in held}
        if kind == "string": return held
        if kind == "bool": return held
        return None
    matched = total = 0
    for case in json.loads(path.read_text())["accept"]:
        doc = value(case["value"])
        if case["variant"] == "int" and doc >= 0:
            continue
        counts = {}
        interned(doc, counts)
        names = sorted(counts, key=str.encode)
        out = bytearray(varint(len(names)))
        for name in names:
            out += varint(len(name.encode())) + name.encode()
        out += b"\x01\x01\x11"
        if "int" not in json.dumps(case["value"]).replace('"uint"', ""):
            dsl(doc, {s: i for i, s in enumerate(names)}, out)
            total += 1
            matched += out.hex() == case["wireHex"]
    print(f"committed wire vectors reproduced (cases without signed integers): {matched}/{total}")


def office(zones, storeys=5):
    """🏢️ Perimeter offices on `storeys` floors: 6 surfaces, 1 window, lighting, equipment, people, infiltration, thermostat and ideal loads per zone."""
    base = json.loads((FIXTURES / "🏛️bestest-600/🔋️model.json").read_text())
    m = copy.deepcopy(base)
    m["name"] = f"Office {storeys} storeys {zones} zones"
    for key in ("zones", "surfaces", "fenestrations", "equipment", "lighting", "people", "infiltrations", "thermostats", "ideal_loads"):
        m[key] = []
    per = -(-zones // storeys)
    for z in range(zones):
        storey, slot = z // per, z % per
        x0, x1, z0, z1, zid = 4.0 * slot, 4.0 * slot + 4.0, 3.0 * storey, 3.0 * storey + 3.0, 1000 + z
        m["zones"].append(dict(base["zones"][0], id=zid, name=f"Office {storey + 1}.{slot + 1:03d}", volume_m3=60.0))
        quads = [
            ("South Wall", "ExteriorWall", [[x0,0.0,z0],[x1,0.0,z0],[x1,0.0,z1],[x0,0.0,z1]]),
            ("East Wall", "ExteriorWall", [[x1,0.0,z0],[x1,5.0,z0],[x1,5.0,z1],[x1,0.0,z1]]),
            ("North Wall", "ExteriorWall", [[x1,5.0,z0],[x0,5.0,z0],[x0,5.0,z1],[x1,5.0,z1]]),
            ("West Wall", "ExteriorWall", [[x0,5.0,z0],[x0,0.0,z0],[x0,0.0,z1],[x0,5.0,z1]]),
            ("Roof", "Roof", [[x0,0.0,z1],[x1,0.0,z1],[x1,5.0,z1],[x0,5.0,z1]]),
            ("Floor", "Floor", [[x0,0.0,z0],[x0,5.0,z0],[x1,5.0,z0],[x1,0.0,z0]]),
        ]
        for i, (name, kind, vertices) in enumerate(quads):
            template = base["surfaces"][4 if kind == "Roof" else 5 if kind == "Floor" else 0]
            m["surfaces"].append(dict(template, id=100000 + 6 * z + i, name=f"{name} {storey + 1}.{slot + 1:03d}", zone_id=zid, vertices_m=vertices))
        m["fenestrations"].append(dict(base["fenestrations"][0], id=200000 + z, name=f"Window {storey + 1}.{slot + 1:03d}", surface_id=100000 + 6 * z, area_m2=4.0))
        m["equipment"].append(dict(base["equipment"][0], id=300000 + z, zone_id=zid))
        m["lighting"].append({"id": 400000 + z, "zone_id": zid, "schedule_id": 1, "watts_per_area": 8.0, "radiant_fraction": 0.4, "visible_fraction": 0.2, "return_air_fraction": 0.0})
        m["people"].append({"id": 450000 + z, "zone_id": zid, "schedule_id": 1, "people_per_area": 0.1, "activity_level_w_per_person": 120.0, "sensible_fraction": 0.6, "radiant_fraction": 0.3})
        for key, start in (("infiltrations", 500000), ("thermostats", 600000), ("ideal_loads", 700000)):
            m[key].append(dict(base[key][0], id=start + z, zone_id=zid))
    return m


def marginal(base, key, item, count=200):
    grown = copy.deepcopy(base)
    items = grown["schedules"][key[10:]] if key.startswith("schedules.") else grown[key]
    for i in range(count):
        items.append(dict(copy.deepcopy(item), id=900000 + i, **({"name": f"{item['name']} {i:03d}"} if "name" in item else {})))
    (p1, r1), (p0, r0) = pack_size(grown), pack_size(base)
    return (r1 - r0) / count, (p1 - p0) / count


def zones_at(limit, field):
    low, high = 1, 8
    while office(high) and field(office(high)) <= limit:
        low, high = high, high * 2
    while high - low > 1:
        mid = (low + high) // 2
        low, high = (mid, high) if field(office(mid)) <= limit else (low, mid)
    return high


def main():
    self_check()
    print("\n| example | JSON bytes | pack body bytes (raw) | pack bytes |")
    for path in sorted(FIXTURES.glob("*bestest*/🔋️model.json")):
        total, raw = pack_size(json.loads(path.read_text()))
        print(f"| {path.parent.name} | {path.stat().st_size} | {raw} | {total} |")
    base = office(50)
    items = {"zone": ("zones", base["zones"][0]), "surface": ("surfaces", base["surfaces"][0]), "window": ("fenestrations", base["fenestrations"][0]),
             "schedule constant": ("schedules.constants", {"id": 0, "value": 21.0}),
             "schedule daily (24 h)": ("schedules.daily", {"id": 0, "name": "Office occupancy", "hourly_values": [0.0]*7 + [0.5, 1.0, 1.0, 1.0, 1.0, 0.8, 1.0, 1.0, 1.0, 1.0, 0.5] + [0.0]*6}),
             "schedule weekly": ("schedules.weekly", {"id": 0, "name": "Office week", "day_schedule_ids": [1, 1, 1, 1, 1, 2, 2], "holiday_schedule_id": 2})}
    print("\n| item | raw bytes each | pack bytes each |")
    for label, (key, item) in items.items():
        raw, packed = marginal(base, key, item)
        print(f"| {label} | {raw:.0f} | {packed:.0f} |")
    print("\n| zones (5 storeys) | JSON compact | pack raw | pack |")
    for n in (5, 50, 200, 500):
        m = office(n)
        total, raw = pack_size(m)
        print(f"| {n} | {len(json.dumps(document_of(m), separators=(',', ':')))} | {raw} | {total} |")
    for label, limit in (("128 KiB", SNAPSHOT_LIMIT), ("256 KiB", MEMBER_LIMIT)):
        print(f"{label}: exceeded from {zones_at(limit, lambda m: pack_size(m)[0])} zones (pack), {zones_at(limit, lambda m: pack_size(m)[1])} zones (uncompressed)")
    if "--full" in sys.argv:
        print(f"8 MiB saved document: about {int((DOCUMENT_LIMIT - pack_size(office(0))[0]) / ((pack_size(office(400))[0] - pack_size(office(200))[0]) / 200))} zones (linear, empty history)")
    epw = (FIXTURES / "🌦️denver-tmy/🌦️.epw").read_text()
    empty = office(5)
    p0, _ = pack_size(empty)
    fields = ["year","month","day","hour","minute","dry_bulb_c","dew_point_c","relative_humidity","atmospheric_pressure_pa","wind_speed_m_s","wind_direction_deg","direct_normal_irradiance_w_m2","diffuse_horizontal_irradiance_w_m2","horizontal_infrared_w_m2","precipitation_mm","snow_depth_mm"]
    source = [0,1,2,3,4,6,7,8,9,21,20,14,15,12,33,30]
    records = []
    for line in epw.splitlines()[8:]:
        cells = line.split(",")
        records.append({name: (int(cells[c]) if i < 5 else float(cells[c])) for i, (name, c) in enumerate(zip(fields, source))})
    print("\n| weather stored as | text/raw bytes added | pack bytes added |")
    for label, value in (("EPW text", epw), ("typed records", {"records": records})):
        total, _ = pack_size(dict(empty, weather=value))
        size = len(epw.encode()) if label == "EPW text" else len(json.dumps(value, separators=(",", ":")))
        print(f"| {label} | {size} | {total - p0} |")


def wire_value(value):
    """📤️ Port of `encode_wire_value`: symbol table, record header, value; the form an operation is stored in."""
    counts = {}
    interned(value, counts)
    names = sorted(counts, key=str.encode)
    out = bytearray(varint(len(names)))
    for name in names:
        out += varint(len(name.encode())) + name.encode()
    out += b"\x01\x01\x11"
    dsl(value, {s: i for i, s in enumerate(names)}, out)
    return bytes(out)


def frame(payload):
    body_len = 2 + len(payload)
    return len(varint(body_len)) + body_len + 8


def history_bytes(ops, verb):
    """📜️ `.spr` bytes one committed edit adds, from the record layout of `encode_edit` and `write_op_meta`: a string-dictionary frame plus an edit frame. Ids are `edit-`/`mutation-` + 16 hex; timestamps, clock and actor references are fixed-width assumptions."""
    n = len(ops)
    edit_id = "edit-" + "0" * 16
    base = "mutation-" + "1" * 16
    width = len(str(n - 1))
    new = [edit_id, base] + ([f"{base}#{i:0{width}d}" for i in range(n)] if n > 1 else [])
    dictionary = 1 + 3 + len(varint(len(new))) + sum(1 + len(s) for s in new)
    ref = 3
    payload = 2 + ref + 7 + 2 + 7 + (1 + len(verb)) + 1 + len(varint(n))
    for op in ops:
        data = wire_value(op)
        payload += 1 + len(varint(len(data))) + len(data)
    meta = 1 + ref + 1 + 2 + 2 + (9 + 6 + 1) + 1 + 32 + 2 * ref
    return frame(bytes(dictionary)) + frame(bytes(payload + n * meta))


def gestures(zones):
    """🖱️ The operations of each gesture on the generated office, as the editor spells them."""
    m = office(zones)
    def move(surfaces):
        return [{"mutation": "replaceSurfaceVertices", "id": s["id"], "newVerticesM": [[float(x) + 1.0, float(y), float(z)] for x, y, z in s["vertices_m"]]} for s in surfaces]
    return [
        ("one field edit", [{"mutation": "changeZoneMultiplier", "id": 1000, "newMultiplier": 2}], "set-zone-property"),
        ("drag one zone", move(m["surfaces"][:6]), "world-pointer-up"),
        ("drag all zones", move(m["surfaces"]), "world-pointer-up"),
        ("multi-edit all zones", [{"mutation": "changeZoneMultiplier", "id": z["id"], "newMultiplier": 2} for z in m["zones"]], "set-zone-property"),
    ]


def report_gestures():
    print("\n| zones | gesture | operations | ids while editing | ids when reopened | history bytes | until 8,192 ids (edit / reopen) | until 8 MiB |")
    for zones in (50, 500):
        pack, _ = pack_size(office(zones))
        for label, ops, verb in gestures(zones):
            n, size = len(ops), history_bytes(ops, verb)
            reopened = n + 1 if n > 1 else 1
            print(f"| {zones} | {label} | {n} | {n} | {reopened} | {size} | {8192 // n} / {8192 // reopened} | {(DOCUMENT_LIMIT - pack) // size} |")


def bulk_gestures(zones):
    """🧺️ `(label, verb, operations today, the one compact operation)` for the gestures that touch many entities."""
    import importlib.util
    spec = importlib.util.spec_from_file_location("bulk", pathlib.Path(__file__).with_name("🐍️bulk-mutation-oracle.py"))
    bulk = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(bulk)
    m = office(zones)
    ids = [z["id"] for z in m["zones"]]
    per = -(-zones // 5)
    rows = {key: [r["id"] for r in m[key]] for key in ("fenestrations", "surfaces", "people", "lighting", "equipment", "infiltrations", "thermostats", "ideal_loads", "zones")}
    deletes = [("deleteFenestration", "fenestrations"), ("deleteSurface", "surfaces"), ("deletePeopleGain", "people"), ("deleteLightingGain", "lighting"), ("deleteEquipmentGain", "equipment"), ("deleteInfiltration", "infiltrations"), ("deleteThermostat", "thermostats"), ("deleteIdealLoads", "ideal_loads"), ("deleteZone", "zones")]
    creates = [(kind.replace("delete", "create"), key) for kind, key in deletes[2:8] if key != "thermostats"]
    def made(kind, key):
        return [{"mutation": kind, **{("newId" if f == "id" else "".join(w.title() if i else w for i, w in enumerate(f.split("_")))): v for f, v in r.items()}} for r in m[key]]
    bundle = [{"mutation": k.replace("create", "delete"), "id": i} for k, key in creates for i in rows[key]] + [op for k, key in creates for op in made(k, key)]
    pairs = [] if zones == 1 else [(100000 + 6 * z + 1, 100000 + 6 * (z + 1) + 3) for z in range(zones - 1) if z % per != per - 1] + [(100000 + 6 * z + 4, 100000 + 6 * (z + per) + 5) for z in range(zones - per)]
    match = [op for a, b in pairs for op in [{"mutation": "connectSurfaces", "surfaceAId": a, "surfaceBId": b}] + [{"mutation": "changeSurfaceClass", "id": i, "newClass": "InteriorWall"} for i in (a, b)] + [{"mutation": f"changeSurface{kind}Exposed", "id": i, "new{kind}Exposed": False} for i in (a, b) for kind in ("Sun", "Wind")]]
    copies = lambda times: [{"mutation": "createRow", "id": 800000 + i, "row": r} for t in range(times) for i, r in enumerate(m["zones"] + m["surfaces"] + m["fenestrations"] + m["people"] + m["lighting"] + m["equipment"] + m["infiltrations"] + m["thermostats"] + m["ideal_loads"])]
    arrangement = lambda **a: {"mutation": "applyArrangement", "ids": ids, "arrangement": a}
    out = [
        ("multi-edit one field", "set-zone-property", [{"mutation": "changeZoneMultiplier", "id": i, "newMultiplier": 2} for i in ids]),
        ("delete selected zones", "delete-entity", [{"mutation": kind, "id": i} for kind, key in deletes for i in rows[key]]),
        ("library bundle (replace loads)", "apply-library-bundle", bundle),
        ("match zones", "match-zones", match),
    ]
    match.sort(key=lambda op: op["mutation"])
    out[3] = ("match zones", "match-zones", match)
    out = [(label, verb, ops, bulk.compact(ops) if len(ops) > 1 else ops[0] if ops else None) for label, verb, ops in out]
    out += [
        ("copy", "copy-zones", copies(1), arrangement(kind="copy", offsetM=[0.0, 20.0, 0.0])),
        ("array, 3 copies", "array-zones", copies(3), arrangement(kind="array", count=3, offsetM=[0.0, 20.0, 0.0])),
        ("storeys, 1 above", "stack-storeys", copies(1), arrangement(kind="storeys", count=1, heightM=3.0)),
        ("mirror in place", "mirror-zones", [{"mutation": "replaceSurfaceVertices", "id": s["id"], "newVerticesM": s["vertices_m"]} for s in m["surfaces"]], arrangement(kind="mirror", fromM=[0.0, 0.0], toM=[0.0, 1.0], inPlace=True)),
        ("open a file (import)", "load-document", [], None),
    ]
    return out


def report_bulk():
    print("\n| zones | gesture | ids before (edit / reopen) | history bytes before | ids after | history bytes after | operation bytes after |")
    for zones in (1, 500):
        for label, verb, ops, one in bulk_gestures(zones):
            n = len(ops)
            before = f"{n} / {n + 1 if n > 1 else n} | {history_bytes(ops, verb) if n else 0}"
            after = f"1 | {history_bytes([one], verb)} | {len(wire_value(one))}" if one else "0 | 0 | 0"
            print(f"| {zones} | {label} | {before} | {after} |")


report_bulk() if "--bulk" in sys.argv else report_gestures() if "--gestures" in sys.argv else main()
