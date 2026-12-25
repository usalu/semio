# 🧪️ Independent generator of the mesh-file goldens. Usage: python3 <this file> <path of the module's 🧪️tests/🧫️fixtures>
import base64, io, json, math, struct, sys, zipfile
from decimal import Decimal
from pathlib import Path

fixtures = Path(sys.argv[1])
spec = json.loads((fixtures / "🔣️.json").read_text())
mesh = spec["mesh"]
texture = base64.b64decode(mesh["texture"]["base64"])


def f32(value):
    return struct.unpack("<f", struct.pack("<f", value))[0] + 0.0


def text(value):
    for digits in range(9):
        short = "%.*e" % (digits, value)
        if f32(float(short)) == value:
            break
    plain = format(Decimal(short), "f")
    return plain.rstrip("0").rstrip(".") if "." in plain else plain


def unit(v):
    length = math.sqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2])
    return [c / length for c in v] if length > 0 else [0.0, 0.0, 0.0]


class Frame:
    def __init__(self, case):
        t = case["transform"]
        q = [f32(c) for c in t["rotation"]]
        length = math.sqrt(q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3])
        x, y, z, w = [c / length for c in q]
        self.rows = [
            [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w)],
            [2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w)],
            [2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y)],
        ]
        self.scale = f32(t["scale"])
        self.translation = [f32(c) for c in t["translation"]]
        self.factor = {"metre": 1.0, "centimetre": 100.0, "millimetre": 1000.0}[case["unit"]]
        self.y_up = case["up"] == "y"

    def rotate(self, v):
        return [r[0] * v[0] + r[1] * v[1] + r[2] * v[2] for r in self.rows]

    def up(self, v):
        x, y, z = v
        return [f32(c) for c in ([x, z, -y] if self.y_up else [x, y, z])]

    def position(self, p):
        r = self.rotate([f32(c) * self.scale for c in p])
        return self.up([(r[i] + self.translation[i]) * self.factor for i in range(3)])

    def normal(self, n):
        return self.up(unit(self.rotate([f32(c) for c in n])))


def package(entries):
    out = io.BytesIO()
    with zipfile.ZipFile(out, "w", zipfile.ZIP_STORED) as archive:
        for name, data in entries:
            info = zipfile.ZipInfo(name, (1980, 1, 1, 0, 0, 0))
            info.create_system = 0
            info.create_version = info.extract_version = 20
            info.external_attr = 0
            archive.writestr(info, data)
    data = bytearray(out.getvalue())
    end = len(data) - 22
    count, at = struct.unpack_from("<H", data, end + 10)[0], struct.unpack_from("<I", data, end + 16)[0]
    for _ in range(count):
        name, extra, comment = struct.unpack_from("<HHH", data, at + 28)
        offset = struct.unpack_from("<I", data, at + 42)[0]
        struct.pack_into("<HH", data, at + 4, 20, 20)
        struct.pack_into("<H", data, at + 8, 0x0800)
        struct.pack_into("<I", data, at + 38, 0)
        struct.pack_into("<H", data, offset + 6, 0x0800)
        at += 46 + name + extra + comment
    return bytes(data)


def obj_zip(case, frame):
    lines = ["# semio remodel", "mtllib model.mtl"]
    lines += ["v " + " ".join(map(text, frame.position(p) + [f32(c / 255) for c in k])) for p, k in zip(mesh["positions"], mesh["colors"])]
    lines += ["vt " + " ".join(text(f32(c)) for c in uv) for uv in mesh["uvs"]]
    lines += ["vn " + " ".join(map(text, frame.normal(n))) for n in mesh["normals"]]
    lines += ["usemtl material"]
    lines += ["f " + " ".join(f"{i + 1}/{i + 1}/{i + 1}" for i in face) for face in mesh["indices"]]
    material = "newmtl material\nKa 1 1 1\nKd 1 1 1\nillum 1\nmap_Kd texture.png\n"
    return package([("model.obj", "".join(l + "\n" for l in lines)), ("model.mtl", material), ("texture.png", texture)])


def stl(case, frame):
    out = b"semio remodel binary STL".ljust(80, b"\0") + struct.pack("<I", len(mesh["indices"]))
    for face in mesh["indices"]:
        a, b, c = [frame.position(mesh["positions"][i]) for i in face]
        p, q = [b[i] - a[i] for i in range(3)], [c[i] - a[i] for i in range(3)]
        normal = [f32(v) for v in unit([p[1] * q[2] - p[2] * q[1], p[2] * q[0] - p[0] * q[2], p[0] * q[1] - p[1] * q[0]])]
        out += struct.pack("<12fH", *normal, *a, *b, *c, 0)
    return out


def ply(case, frame):
    surface = case["format"] == "plyBinary"
    head = ["ply", "format binary_little_endian 1.0", "comment semio remodel", f"element vertex {len(mesh['positions'])}"]
    head += [f"property float {n}" for n in ("x", "y", "z", "nx", "ny", "nz")] + [f"property uchar {n}" for n in ("red", "green", "blue")]
    if surface:
        head += ["property float s", "property float t", f"element face {len(mesh['indices'])}", "property list uchar int vertex_indices"]
    out = "".join(l + "\n" for l in head + ["end_header"]).encode()
    for i, p in enumerate(mesh["positions"]):
        out += struct.pack("<6f3B", *frame.position(p), *frame.normal(mesh["normals"][i]), *mesh["colors"][i])
        if surface:
            out += struct.pack("<2f", *mesh["uvs"][i])
    if surface:
        for face in mesh["indices"]:
            out += struct.pack("<B3i", 3, *face)
    return out


def three_mf(case, frame):
    types = (
        '<?xml version="1.0" encoding="UTF-8"?>\n<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">'
        '<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>'
        '<Default Extension="model" ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml"/></Types>\n'
    )
    rels = (
        '<?xml version="1.0" encoding="UTF-8"?>\n<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
        '<Relationship Target="/3D/3dmodel.model" Id="rel0" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/></Relationships>\n'
    )
    length = {"metre": "meter", "centimetre": "centimeter", "millimetre": "millimeter"}[case["unit"]]
    lines = [
        '<?xml version="1.0" encoding="UTF-8"?>',
        f'<model unit="{length}" xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02" xmlns:m="http://schemas.microsoft.com/3dmanufacturing/material/2015/02">',
        "<resources>",
        '<m:colorgroup id="1">',
    ]
    lines += ['<m:color color="#%02X%02X%02X"/>' % tuple(k) for k in mesh["colors"]]
    lines += ["</m:colorgroup>", '<object id="2" type="model" pid="1" pindex="0">', "<mesh>", "<vertices>"]
    lines += ['<vertex x="%s" y="%s" z="%s"/>' % tuple(map(text, frame.position(p))) for p in mesh["positions"]]
    lines += ["</vertices>", "<triangles>"]
    lines += [f'<triangle v1="{a}" v2="{b}" v3="{c}" pid="1" p1="{a}" p2="{b}" p3="{c}"/>' for a, b, c in mesh["indices"]]
    lines += ["</triangles>", "</mesh>", "</object>", "</resources>", "<build>", '<item objectid="2"/>', "</build>", "</model>"]
    return package([("[Content_Types].xml", types), ("_rels/.rels", rels), ("3D/3dmodel.model", "".join(l + "\n" for l in lines))])


def linear(channel):
    value = channel / 255
    value = value / 12.92 if value <= 0.04045 else ((value + 0.055) / 1.055) ** 2.4
    return math.floor(value * 65535 + 0.5)


def glb(case, frame):
    positions = [frame.position(p) for p in mesh["positions"]]
    count, textured = len(positions), not case.get("untextured")
    views, accessors, attributes, body = [], [], [], bytearray()

    def view(data, target=None):
        views.append('{"buffer":0,"byteOffset":%d,"byteLength":%d%s}' % (len(body), len(data), ',"target":%d' % target if target else ""))
        body.extend(data + b"\0" * (-len(data) % 4))
        return len(views) - 1

    def attribute(name, data, component, kind, extra=""):
        attributes.append('"%s":%d' % (name, len(accessors)))
        accessors.append('{"bufferView":%d,"componentType":%d,"count":%d,"type":"%s"%s}' % (view(data, 34962), component, count, kind, extra))

    listed = lambda values: "[" + ",".join(map(text, values)) + "]"
    bounds = ',"min":%s,"max":%s' % (listed([min(p[a] for p in positions) for a in range(3)]), listed([max(p[a] for p in positions) for a in range(3)]))
    attribute("POSITION", b"".join(struct.pack("<3f", *p) for p in positions), 5126, "VEC3", bounds)
    attribute("NORMAL", b"".join(struct.pack("<3f", *frame.normal(n)) for n in mesh["normals"]), 5126, "VEC3")
    attribute("TEXCOORD_0", b"".join(struct.pack("<2f", f32(u), f32(1 - f32(v))) for u, v in mesh["uvs"]), 5126, "VEC2")
    if not textured:
        attribute("COLOR_0", b"".join(struct.pack("<4H", *map(linear, k), 65535) for k in mesh["colors"]), 5123, "VEC4", ',"normalized":true')
    flat = [i for face in mesh["indices"] for i in face]
    index = len(accessors)
    accessors.append('{"bufferView":%d,"componentType":5125,"count":%d,"type":"SCALAR"}' % (view(struct.pack("<%dI" % len(flat), *flat), 34963), len(flat)))
    images, base = "", '"baseColorFactor":[1,1,1,1]'
    if textured:
        images = '"textures":[{"source":0}],"images":[{"bufferView":%d,"mimeType":"image/png"}],' % view(texture)
        base = '"baseColorTexture":{"index":0}'
    document = (
        '{"asset":{"version":"2.0","generator":"semio remodel"},"scene":0,"scenes":[{"nodes":[0]}],"nodes":[{"mesh":0}],'
        '"meshes":[{"primitives":[{"attributes":{%s},"indices":%d,"material":0}]}],"materials":[{"pbrMetallicRoughness":{%s,"metallicFactor":0}}],'
        '%s"accessors":[%s],"bufferViews":[%s],"buffers":[{"byteLength":%d}]}'
    ) % (",".join(attributes), index, base, images, ",".join(accessors), ",".join(views), len(body))
    document = (document + " " * (-len(document) % 4)).encode()
    return b"glTF" + struct.pack("<II", 2, 28 + len(document) + len(body)) + struct.pack("<I", len(document)) + b"JSON" + document + struct.pack("<I", len(body)) + b"BIN\0" + bytes(body)


def las(case, frame):
    positions = [frame.position(p) for p in mesh["positions"]]
    step = 0.001 * frame.factor
    low = [min(p[a] for p in positions) for a in range(3)]
    high = [max(p[a] for p in positions) for a in range(3)]
    name = b"semio remodel".ljust(32, b"\0")
    out = b"LASF".ljust(24, b"\0") + bytes([1, 2]) + name + name
    out += struct.pack("<IHIIBH6I", 0, 227, 227, 0, 2, 26, len(positions), len(positions), 0, 0, 0, 0)
    out += struct.pack("<12d", step, step, step, *low, high[0], low[0], high[1], low[1], high[2], low[2])
    for point, color in zip(positions, mesh["colors"]):
        grid = [math.floor((point[a] - low[a]) / step + 0.5) for a in range(3)]
        out += struct.pack("<3iHBBbBH3H", *grid, 0, 9, 0, 0, 0, 0, *[c * 257 for c in color])
    return out


writers = {"glb": glb, "las": las, "objZip": obj_zip, "stlBinary": stl, "plyBinary": ply, "plyCloud": ply, "threeMf": three_mf}
for case in spec["cases"]:
    data = writers[case["format"]](case, Frame(case))
    (fixtures / f"📦️{case['name']}.b64").write_text(base64.b64encode(data).decode() + "\n")
    print(case["name"], len(data))
