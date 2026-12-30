"""🧫️ Writes the exchange-format fixtures of the gismap with the Python standard library only (struct, zipfile, math).
Usage: python3 -I c-fixtures.py"""
import base64, io, json, math, os, struct, zipfile

HERE = os.path.dirname(os.path.abspath(__file__))
TARGET = os.path.abspath(os.path.join(HERE, "../../../../../../../..", "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🗺️exchange/🧪️tests/🧫️fixtures/🗂️formats/🔣️.json"))
encode = lambda data: base64.b64encode(data).decode("ascii")


def box(points):
    xs, ys = [p[0] for p in points], [p[1] for p in points]
    return struct.pack("<4d", min(xs), min(ys), max(xs), max(ys))


def record(kind, geometry):
    if geometry is None:
        return struct.pack("<i", 0)
    if kind in (1, 11):
        return struct.pack("<i2d", kind, *geometry[:2]) + (struct.pack("<2d", geometry[2], 0.0) if kind == 11 else b"")
    if kind in (8, 18):
        body = struct.pack("<i", kind) + box(geometry) + struct.pack("<i", len(geometry)) + b"".join(struct.pack("<2d", *p[:2]) for p in geometry)
        if kind == 18:
            body += struct.pack("<2d", min(p[2] for p in geometry), max(p[2] for p in geometry)) + b"".join(struct.pack("<d", p[2]) for p in geometry)
        return body
    points = [p for part in geometry for p in part]
    starts, at = [], 0
    for part in geometry:
        starts.append(at)
        at += len(part)
    body = struct.pack("<i", kind) + box(points) + struct.pack("<2i", len(geometry), len(points)) + struct.pack("<%di" % len(starts), *starts) + b"".join(struct.pack("<2d", *p[:2]) for p in points)
    if kind in (13, 15):
        body += struct.pack("<2d", min(p[2] for p in points), max(p[2] for p in points)) + b"".join(struct.pack("<d", p[2]) for p in points)
    return body


def shp(kind, geometries):
    records = b"".join(struct.pack(">2i", number + 1, len(content) // 2) + content for number, content in enumerate(record(kind, g) for g in geometries))
    header = struct.pack(">i5ii", 9994, 0, 0, 0, 0, 0, (100 + len(records)) // 2) + struct.pack("<2i", 1000, kind) + bytes(64)
    return header + records


def dbf(fields, rows, encoding, deleted=()):
    header = 32 + 32 * len(fields) + 1
    width = 1 + sum(length for _, _, length, _ in fields)
    out = struct.pack("<4BIHH20x", 3, 126, 12, 27, len(rows), header, width)
    for name, kind, length, decimals in fields:
        out += struct.pack("<11sc4xBB14x", name.encode(encoding), kind.encode(), length, decimals)
    out += b"\x0d"
    for index, row in enumerate(rows):
        out += b"*" if index in deleted else b" "
        for (name, kind, length, decimals), value in zip(fields, row):
            data = value.encode(encoding)[:length]
            out += data.rjust(length) if kind in "NF" else data.ljust(length)
    return out + b"\x1a"


def archive(entries, method=zipfile.ZIP_DEFLATED):
    buffer = io.BytesIO()
    with zipfile.ZipFile(buffer, "w", method) as z:
        for name, data in entries:
            z.writestr(zipfile.ZipInfo(name, (1980, 1, 1, 0, 0, 0)), data, method)
    with zipfile.ZipFile(io.BytesIO(buffer.getvalue())) as z:
        assert z.testzip() is None
    return buffer.getvalue()


A, E2 = 6378137.0, (1 / 298.257223563) * (2 - 1 / 298.257223563)


def utm_forward(lon, lat, zone, south):
    """📐️ Snyder, USGS PP 1395, equations 8-9 to 8-15: independent of the Krüger series of the reader."""
    k0, lat, meridian = 0.9996, math.radians(lat), math.radians(6 * zone - 183)
    ep2 = E2 / (1 - E2)
    n = A / math.sqrt(1 - E2 * math.sin(lat) ** 2)
    t, c = math.tan(lat) ** 2, ep2 * math.cos(lat) ** 2
    a = math.cos(lat) * (math.radians(lon) - meridian)
    m = A * ((1 - E2 / 4 - 3 * E2**2 / 64 - 5 * E2**3 / 256) * lat - (3 * E2 / 8 + 3 * E2**2 / 32 + 45 * E2**3 / 1024) * math.sin(2 * lat) + (15 * E2**2 / 256 + 45 * E2**3 / 1024) * math.sin(4 * lat) - (35 * E2**3 / 3072) * math.sin(6 * lat))
    x = k0 * n * (a + (1 - t + c) * a**3 / 6 + (5 - 18 * t + t**2 + 72 * c - 58 * ep2) * a**5 / 120) + 500000
    y = k0 * (m + n * math.tan(lat) * (a**2 / 2 + (5 - t + 9 * c + 4 * c**2) * a**4 / 24 + (61 - 58 * t + t**2 + 600 * c - 330 * ep2) * a**6 / 720))
    return [x, y + (10000000 if south else 0)]


def mercator_forward(lon, lat):
    return [A * math.radians(lon), A * math.log(math.tan(math.pi / 4 + math.radians(lat) / 2))]


def swiss_forward(lon, lat):
    """📐️ swisstopo's approximate formulas WGS84 to LV95, the other direction of the reader's."""
    phi, lam = (lat * 3600 - 169028.66) / 10000, (lon * 3600 - 26782.5) / 10000
    east = 2600072.37 + 211455.93 * lam - 10938.51 * lam * phi - 0.36 * lam * phi**2 - 44.54 * lam**3
    north = 1200147.07 + 308807.95 * phi + 3745.25 * lam**2 + 76.63 * phi**2 - 194.56 * lam**2 * phi + 119.79 * phi**3
    return [east, north]


ESRI_LV95 = 'PROJCS["CH1903+_LV95",GEOGCS["GCS_CH1903+",DATUM["D_CH1903+",SPHEROID["Bessel_1841",6377397.155,299.1528128]],PRIMEM["Greenwich",0.0],UNIT["Degree",0.0174532925199433]],PROJECTION["Hotine_Oblique_Mercator_Azimuth_Center"],PARAMETER["False_Easting",2600000.0],PARAMETER["False_Northing",1200000.0],PARAMETER["Scale_Factor",1.0],PARAMETER["Azimuth",90.0],PARAMETER["Longitude_Of_Center",7.439583333333333],PARAMETER["Latitude_Of_Center",46.95240555555556],UNIT["Meter",1.0]]'
ESRI_LV03 = ESRI_LV95.replace("CH1903+_LV95", "CH1903_LV03").replace("GCS_CH1903+", "GCS_CH1903").replace("D_CH1903+", "D_CH1903").replace("2600000.0", "600000.0").replace("1200000.0", "200000.0")
ESRI_UTM = 'PROJCS["WGS_1984_UTM_Zone_32N",GEOGCS["GCS_WGS_1984",DATUM["D_WGS_1984",SPHEROID["WGS_1984",6378137.0,298.257223563]],PRIMEM["Greenwich",0.0],UNIT["Degree",0.0174532925199433]],PROJECTION["Transverse_Mercator"],PARAMETER["False_Easting",500000.0],PARAMETER["False_Northing",0.0],PARAMETER["Central_Meridian",9.0],PARAMETER["Scale_Factor",0.9996],PARAMETER["Latitude_Of_Origin",0.0],UNIT["Meter",1.0]]'
ESRI_WGS = 'GEOGCS["GCS_WGS_1984",DATUM["D_WGS_1984",SPHEROID["WGS_1984",6378137.0,298.257223563]],PRIMEM["Greenwich",0.0],UNIT["Degree",0.0174532925199433]]'
OGC_WEB = 'PROJCS["WGS 84 / Pseudo-Mercator",GEOGCS["WGS 84",DATUM["WGS_1984",SPHEROID["WGS 84",6378137,298.257223563]],AUTHORITY["EPSG","4326"]],PROJECTION["Mercator_1SP"],PARAMETER["central_meridian",0],PARAMETER["scale_factor",1],PARAMETER["false_easting",0],PARAMETER["false_northing",0],UNIT["metre",1],AUTHORITY["EPSG","3857"]]'
ETRS_UTM = 'PROJCS["ETRS89 / UTM zone 33N",GEOGCS["ETRS89",DATUM["European_Terrestrial_Reference_System_1989",SPHEROID["GRS 1980",6378137,298.257222101]],PRIMEM["Greenwich",0],UNIT["degree",0.0174532925199433]],PROJECTION["Transverse_Mercator"],PARAMETER["latitude_of_origin",0],PARAMETER["central_meridian",15],PARAMETER["scale_factor",0.9996],PARAMETER["false_easting",500000],PARAMETER["false_northing",0],UNIT["metre",1]]'
NAD27 = 'PROJCS["NAD_1927_UTM_Zone_17N",GEOGCS["GCS_North_American_1927",DATUM["D_North_American_1927",SPHEROID["Clarke_1866",6378206.4,294.9786982]],PRIMEM["Greenwich",0.0],UNIT["Degree",0.0174532925199433]],PROJECTION["Transverse_Mercator"],PARAMETER["False_Easting",500000.0],PARAMETER["False_Northing",0.0],PARAMETER["Central_Meridian",-81.0],PARAMETER["Scale_Factor",0.9996],UNIT["Meter",1.0]]'
LAMBERT = 'PROJCS["RGF93_Lambert_93",GEOGCS["GCS_RGF_1993",DATUM["D_RGF_1993",SPHEROID["GRS_1980",6378137.0,298.257222101]],PRIMEM["Greenwich",0.0],UNIT["Degree",0.0174532925199433]],PROJECTION["Lambert_Conformal_Conic"],PARAMETER["False_Easting",700000.0],UNIT["Meter",1.0]]'

definitions = [
        {"prj": ESRI_WGS, "system": "WGS84"}, {"prj": ESRI_LV95, "system": "LV95"}, {"prj": ESRI_LV03, "system": "LV03"}, {"prj": ESRI_UTM, "system": "UTM 32N"},
        {"prj": ETRS_UTM, "system": "UTM 33N"}, {"prj": OGC_WEB, "system": "Web Mercator"}, {"prj": NAD27, "refused": "NAD_1927_UTM_Zone_17N"}, {"prj": LAMBERT, "refused": "RGF93_Lambert_93"},
        {"prj": "nonsense", "refused": "nonsense"},
]
crs = {
    "points": [],
}
for system, lon, lat, forward, tolerance in [
    ("utm32n", 7.4474, 46.948, lambda a, b: utm_forward(a, b, 32, False), 1e-7),
    ("utm32n", 11.9, 55.0, lambda a, b: utm_forward(a, b, 32, False), 1e-7),
    ("utm33n", 14.42, 50.087, lambda a, b: utm_forward(a, b, 33, False), 1e-7),
    ("utm19s", -70.65, -33.45, lambda a, b: utm_forward(a, b, 19, True), 1e-7),
    ("webMercator", 7.4474, 46.948, mercator_forward, 2e-9),
    ("webMercator", -122.4, -37.8, mercator_forward, 2e-9),
    ("lv95", 7.4474, 46.948, swiss_forward, 2e-5),
    ("lv95", 9.83, 46.5, swiss_forward, 2e-5),
    ("lv03", 6.1432, 46.2044, lambda a, b: [v - o for v, o in zip(swiss_forward(a, b), (2000000, 1000000))], 2e-5),
]:
    crs["points"].append({"system": system, "projected": forward(lon, lat), "degrees": [lon, lat], "tolerance": tolerance})
crs["points"].append({"system": "lv95", "projected": [2700000.0, 1100000.0], "degrees": [8 + 43 / 60 + 49.79 / 3600, 46 + 2 / 60 + 38.87 / 3600], "tolerance": 3e-5})

outer = [[7.0, 46.0], [7.0, 46.4], [7.4, 46.4], [7.4, 46.0], [7.0, 46.0]]
hole = [[7.1, 46.1], [7.2, 46.1], [7.2, 46.2], [7.1, 46.2], [7.1, 46.1]]
island = [[8.0, 46.0], [8.0, 46.1], [8.1, 46.1], [8.1, 46.0], [8.0, 46.0]]
FIELDS = [("id", "C", 8, 0), ("name", "C", 16, 0), ("height", "N", 8, 2), ("count", "N", 6, 0), ("open", "L", 1, 0), ("since", "D", 8, 0)]
shapes = [
    {"name": "points with heights", "shp": shp(11, [[7.5, 46.5, 540.0], None, [7.6, 46.6, 560.5]]), "dbf": dbf(FIELDS, [["a", "Zürich €", "4.50", "3", "T", "20261227"], ["b", "", "", "", "?", ""], ["c", "Genève", "", "-2", "F", ""]], "cp1252"), "cpg": "1252",
     "shapes": [{"Point": [7.5, 46.5, 540.0]}, None, {"Point": [7.6, 46.6, 560.5]}],
     "rows": [{"id": "a", "name": "Zürich €", "height": 4.5, "count": 3, "open": True, "since": "2026-12-27"}, {"id": "b"}, {"id": "c", "name": "Genève", "count": -2, "open": False}]},
    {"name": "multipoints", "shp": shp(8, [[[7.0, 46.0], [7.1, 46.1]]]), "dbf": dbf(FIELDS[:2], [["m", "Bärn"]], "utf-8"), "cpg": "UTF-8",
     "shapes": [{"MultiPoint": [[7.0, 46.0], [7.1, 46.1]]}], "rows": [{"id": "m", "name": "Bärn"}]},
    {"name": "lines in parts, one row deleted", "shp": shp(3, [[[[7.0, 46.0], [7.1, 46.0]]], [[[7.0, 46.5], [7.1, 46.5]], [[7.2, 46.6], [7.3, 46.6], [7.4, 46.7]]]]), "dbf": dbf(FIELDS[:2], [["x", "gone"], ["y", "Grüße"]], "cp1252", deleted=(0,)), "cpg": None,
     "shapes": [{"Line": [[7.0, 46.0], [7.1, 46.0]]}, {"MultiLine": [[[7.0, 46.5], [7.1, 46.5]], [[7.2, 46.6], [7.3, 46.6], [7.4, 46.7]]]}], "rows": [None, {"id": "y", "name": "Grüße"}]},
    {"name": "a polygon with a hole and a second part", "shp": shp(5, [[outer, hole, island], [island]]), "dbf": dbf(FIELDS[:1], [["p"], ["q"]], "utf-8"), "cpg": None,
     "shapes": [{"MultiPolygon": [[outer, hole], [island]]}, {"Polygon": [island]}], "rows": [{"id": "p"}, {"id": "q"}]},
]
for case in shapes:
    case["shp"], case["dbf"] = encode(case["shp"]), encode(case["dbf"])

lv95 = [swiss_forward(*p) for p in ([7.4474, 46.948], [8.5417, 47.3769])]
swiss_zip = [("data/orte.shp", shp(1, lv95)), ("data/orte.dbf", dbf(FIELDS[:2], [["bern", "Bern"], ["zuerich", "Zürich"]], "utf-8")), ("data/orte.prj", ESRI_LV95.encode()), ("data/orte.cpg", b"UTF-8"), ("__MACOSX/data/._orte.shp", b"junk"), ("data/fluss.SHP", shp(3, [[[[7.0, 46.0], [7.1, 46.1]]]]))]
kml = '<?xml version="1.0" encoding="UTF-8"?><kml xmlns="http://www.opengis.net/kml/2.2"><Document><Placemark id="a"><name>Zürich</name><Point><coordinates>8.5417,47.3769</coordinates></Point></Placemark></Document></kml>'.encode()
archives = [
    {"name": "swiss.zip", "bytes": archive(swiss_zip), "entries": [name for name, _ in swiss_zip], "positions": [[7.4474, 46.948], [8.5417, 47.3769]], "tolerance": 2e-5},
    {"name": "stored.zip", "bytes": archive([("a.shp", shp(1, [[7.0, 46.0]]))], zipfile.ZIP_STORED), "entries": ["a.shp"], "positions": [[7.0, 46.0]], "tolerance": 1e-9},
    {"name": "plan.kmz", "bytes": archive([("files/icon.png", b"\x89PNG"), ("doc.kml", kml)]), "entries": ["files/icon.png", "doc.kml"], "positions": [[8.5417, 47.3769]], "tolerance": 1e-9},
    {"name": "bomb.zip", "bytes": archive([("a.shp", bytes(64 * 1024 * 1024))]), "entries": ["a.shp"], "refused": True},
]
for case in archives:
    case["bytes"] = encode(case["bytes"])

arcs = [[[0, 0], [100, 0], [0, 100]], [[100, 100], [-100, 0], [0, -100]], [[20, 20], [20, 0], [0, 20], [-20, -20]]]
scale, translate = [0.001, 0.001], [7.0, 46.0]


def decoded(arc):
    x = y = 0
    out = []
    for dx, dy in arc:
        x, y = x + dx, y + dy
        out.append([x * scale[0] + translate[0], y * scale[1] + translate[1]])
    return out


first, second, third = (decoded(arc) for arc in arcs)
topology = {
    "type": "Topology", "transform": {"scale": scale, "translate": translate},
    "objects": {"all": {"type": "GeometryCollection", "geometries": [
        {"type": "Polygon", "id": "square", "properties": {"name": "Square", "floors": 2}, "arcs": [[0, 1], [2]]},
        {"type": "LineString", "arcs": [-1]},
        {"type": "MultiLineString", "arcs": [[0], [-2]]},
        {"type": "Point", "coordinates": [50, 60]},
        {"type": "MultiPoint", "coordinates": [[0, 0], [10, 10]]},
        {"type": None},
    ]}},
    "arcs": arcs,
}
topojson = [{"document": topology, "shapes": [
    {"Polygon": [first + second[1:], third]},
    {"Line": first[::-1]},
    {"MultiLine": [first, second[::-1]]},
    {"Point": [50 * scale[0] + translate[0], 60 * scale[1] + translate[1]]},
    {"MultiPoint": [[translate[0], translate[1]], [10 * scale[0] + translate[0], 10 * scale[1] + translate[1]]]},
]}]

wkt = {
    "accepted": [
        {"text": "POINT (7 46)", "shapes": [{"Point": [7, 46]}]},
        {"text": "point z(7 46 500);POINT M (7 46 9)\nPOINT ZM (7 46 500 9)", "shapes": [{"Point": [7, 46, 500]}, {"Point": [7, 46]}, {"Point": [7, 46, 500]}]},
        {"text": "SRID=2056;POINT (2600000 1200000)\nLINESTRING EMPTY", "shapes": [{"Point": [2600000, 1200000]}], "srid": 2056},
        {"text": "MULTIPOINT ((1 2), (3 4))\nMULTIPOINT (1 2, 3 4)", "shapes": [{"MultiPoint": [[1, 2], [3, 4]]}, {"MultiPoint": [[1, 2], [3, 4]]}]},
        {"text": "MULTILINESTRING ((1 2, 3 4), (5 6, 7 8))", "shapes": [{"MultiLine": [[[1, 2], [3, 4]], [[5, 6], [7, 8]]]}]},
        {"text": "MULTIPOLYGON (((0 0, 4 0, 4 4, 0 0), (1 1, 2 1, 2 2, 1 1)), ((5 5, 6 5, 6 6, 5 5)))", "shapes": [{"MultiPolygon": [[[[0, 0], [4, 0], [4, 4], [0, 0]], [[1, 1], [2, 1], [2, 2], [1, 1]]], [[[5, 5], [6, 5], [6, 6], [5, 5]]]]}]},
        {"text": "GEOMETRYCOLLECTION (POINT (1 2), LINESTRING (1 2, 3 4))", "shapes": [{"Collection": [{"Point": [1, 2]}, {"Line": [[1, 2], [3, 4]]}]}]},
    ],
    "refused": ["CIRCLE (1 2)", "POINT (1)", "POINT (1 2", "POINT (1 nan)", "POINT (1 2) x", "POINT (1 2, 3 4)", "GEOMETRYCOLLECTION (" * 40 + "POINT (1 2)" + ")" * 40, "POLYGON (((((((((((", "Ω"],
}

SHARED = os.path.abspath(os.path.join(HERE, "../../../../../../../..", "🧰️framework/🔨️modules/🗺️surface/🧭️geodetic-projection/🧪️tests/🔣️.json"))
with open(SHARED, encoding="utf-8") as held:
    shared = json.load(held)
shared["definitions"] = definitions
with open(SHARED, "w", encoding="utf-8") as out:
    json.dump(shared, out, ensure_ascii=False, indent=1)
    out.write("\n")
os.makedirs(os.path.dirname(TARGET), exist_ok=True)
with open(TARGET, "w", encoding="utf-8") as out:
    json.dump({"crs": crs, "shapefile": shapes, "archives": archives, "topojson": topojson, "wkt": wkt}, out, ensure_ascii=False, indent=1)
    out.write("\n")
print(TARGET, os.path.getsize(TARGET))


def caption_oracle(properties, language):
    if "label" in properties and properties["label"] != "":
        return properties["label"]
    lowered = [(key.lower(), value) for key, value in properties.items()]
    for wanted in ["label", "name", "title", "bezeichnung"] + (["name:" + language] if language else []):
        for key, value in lowered:
            if key == wanted and (isinstance(value, str) and value.strip() or type(value) in (int, float)):
                return str(value)
    return properties.get("label")


captions = []
for properties, language, label in [
    ({"name": "Bern"}, "en", "Bern"), ({"NAME": "Thun"}, "", "Thun"), ({"Title": "Depot", "Bezeichnung": "Lager"}, "de", "Depot"),
    ({"BEZEICHNUNG": "Lager"}, "de", "Lager"), ({"name:de": "Genf", "name:en": "Geneva"}, "de", "Genf"), ({"name:de": "Genf", "name:en": "Geneva"}, "en", "Geneva"),
    ({"name:de": "Genf"}, "", None), ({"label": "Own", "name": "Other"}, "en", "Own"), ({"Label": "Mine", "name": "Other"}, "en", "Mine"),
    ({"label": "", "name": "Biel"}, "en", "Biel"), ({"name": "  ", "title": 7}, "en", "7"), ({"name": True}, "en", None), ({"kind": "x"}, "en", None), ({"label": 3}, "en", 3),
]:
    assert caption_oracle(properties, language) == label, (properties, language)
    captions.append({"properties": properties, "language": language, **({} if label is None else {"label": label})})
CAPTIONS = os.path.abspath(os.path.join(HERE, "../../../../../../../..", "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🔣️json/🔖️rfc8259/🌍️geojson/🏷️caption/🧪️tests/🔣️.json"))
with open(CAPTIONS, "w", encoding="utf-8") as out:
    json.dump(captions, out, ensure_ascii=False, indent=1)
    out.write("\n")
