"""🧪️ Writes independent sample files of the new exchange formats with the Python standard library only: Shapefile in LV95, KMZ, TopoJSON, WKT, 5,000 GeoJSON points, SRTM and GeoTIFF tiles and a PNG heightmap. Usage: python3 -I samples.py <folder>"""
import io, json, math, os, struct, sys, zipfile, zlib

if __name__ == "__main__":
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    save = lambda name, data: open(os.path.join(out, name), "wb").write(data)

    # LV95 of Bern (2600000/1200000 is the origin of the system, 7.43863 E 46.95108 N), Thun and Biel
    places = [("Bern", 2600000.0, 1200000.0), ("Thun", 2614600.0, 1178600.0), ("Biel", 2585300.0, 1220800.0)]
    records = b"".join(struct.pack(">ii", number, 10) + struct.pack("<idd", 1, east, north) for number, (_, east, north) in enumerate(places, 1))
    box = struct.pack("<8d", min(p[1] for p in places), min(p[2] for p in places), max(p[1] for p in places), max(p[2] for p in places), 0, 0, 0, 0)
    shp = struct.pack(">7i", 9994, 0, 0, 0, 0, 0, (100 + len(records)) // 2) + struct.pack("<2i", 1000, 1) + box + records
    row = lambda name: b" " + name.encode("cp1252").ljust(20) + str(len(name)).rjust(6).encode()
    fields = b"NAME".ljust(11, b"\0") + b"C" + bytes(4) + bytes([20, 0]) + bytes(14) + b"RANK".ljust(11, b"\0") + b"N" + bytes(4) + bytes([6, 0]) + bytes(14)
    dbf = struct.pack("<4BIHH20x", 3, 126, 12, 27, len(places), 32 + 64 + 1, 27) + fields + b"\r" + b"".join(row(p[0]) for p in places) + b"\x1a"
    prj = 'PROJCS["CH1903+_LV95",GEOGCS["GCS_CH1903+",DATUM["D_CH1903+",SPHEROID["Bessel_1841",6377397.155,299.1528128]],PRIMEM["Greenwich",0.0],UNIT["Degree",0.0174532925199433]],PROJECTION["Hotine_Oblique_Mercator_Azimuth_Center"],PARAMETER["False_Easting",2600000.0],PARAMETER["False_Northing",1200000.0],PARAMETER["Scale_Factor",1.0],PARAMETER["Azimuth",90.0],PARAMETER["Longitude_Of_Center",7.439583333333333],PARAMETER["Latitude_Of_Center",46.95240555555556],UNIT["Meter",1.0]]'
    with zipfile.ZipFile(os.path.join(out, "swiss.zip"), "w", zipfile.ZIP_DEFLATED) as archive:
        archive.writestr("swiss.shp", shp); archive.writestr("swiss.dbf", dbf); archive.writestr("swiss.prj", prj)

    kml = '<?xml version="1.0"?><kml xmlns="http://www.opengis.net/kml/2.2"><Document><Placemark><name>Lake loop</name><Polygon><outerBoundaryIs><LinearRing><coordinates>7.6,46.7 7.8,46.7 7.8,46.8 7.6,46.8 7.6,46.7</coordinates></LinearRing></outerBoundaryIs></Polygon></Placemark></Document></kml>'
    with zipfile.ZipFile(os.path.join(out, "lake.kmz"), "w", zipfile.ZIP_DEFLATED) as archive:
        archive.writestr("doc.kml", kml)

    save("two.topojson", json.dumps({"type": "Topology", "transform": {"scale": [0.001, 0.001], "translate": [7, 46]}, "arcs": [[[0, 0], [100, 0], [0, 100]], [[100, 100], [-100, 0], [0, -100]], [[100, 0], [100, 0], [0, 100], [-100, 0]]], "objects": {"parcels": {"type": "GeometryCollection", "geometries": [{"type": "Polygon", "arcs": [[0, 1]], "properties": {"name": "West"}}]}}}).encode())
    save("shapes.wkt", b"MULTIPOINT((7.1 46.9),(7.2 46.95))\nLINESTRING(7 46.5, 7.5 46.6, 8 46.5)\n")
    size = int(sys.argv[2]) if len(sys.argv) > 2 else 5000
    save(f"points-{size}.geojson", json.dumps({"type": "FeatureCollection", "features": [{"type": "Feature", "properties": {"name": f"P{i}", "value": i % 97}, "geometry": {"type": "Point", "coordinates": [round(6 + (i % 100) * 0.04, 5), round(45.9 + (i // 100) * 0.035, 5)]}} for i in range(size)]}).encode())

    height = lambda x, y: 1200 + 900 * math.exp(-((x - 0.5) ** 2 + (y - 0.4) ** 2) * 18) + 120 * math.sin(9 * x) * math.cos(7 * y)
    side = 1201
    save("N46E007.hgt", b"".join(struct.pack(f">{side}h", *(int(height(x / (side - 1), y / (side - 1))) for x in range(side))) for y in range(side)))
    side = 300
    raster = b"".join(struct.pack(f"<{side}f", *(height(x / (side - 1), y / (side - 1)) for x in range(side))) for y in range(side))
    packed = zlib.compress(raster)
    entries, extra, start = [], b"", 8 + 2 + 13 * 12 + 4
    def tag(number, kind, values, form):
        global extra
        data = struct.pack("<" + form * len(values), *values)
        if len(data) <= 4:
            entries.append(struct.pack("<HHI", number, kind, len(values)) + data.ljust(4, b"\0"))
        else:
            entries.append(struct.pack("<HHII", number, kind, len(values), start + len(extra)))
            extra += data
    tag(256, 4, [side], "I"); tag(257, 4, [side], "I"); tag(258, 3, [32], "H"); tag(259, 3, [8], "H"); tag(262, 3, [1], "H")
    offset_at = len(entries); entries.append(b"")
    tag(277, 3, [1], "H"); tag(278, 4, [side], "I"); tag(279, 4, [len(packed)], "I"); tag(339, 3, [3], "H")
    tag(33550, 12, [10.0, 10.0, 0.0], "d"); tag(33922, 12, [0.0, 0.0, 0.0, 380000.0, 5200000.0, 0.0], "d"); tag(34735, 3, [1, 1, 0, 3, 1024, 0, 1, 1, 1025, 0, 1, 1, 3072, 0, 1, 32632], "H")
    entries[offset_at] = struct.pack("<HHII", 273, 4, 1, start + len(extra))
    save("utm32.tif", b"II*\0" + struct.pack("<IH", 8, len(entries)) + b"".join(entries) + struct.pack("<I", 0) + extra + packed)
    side = 257
    rows = b"".join(b"\0" + struct.pack(f">{side}H", *(int((height(x / 256, y / 256) - 900) / 1500 * 65535) for x in range(side))) for y in range(side))
    chunk = lambda name, data: struct.pack(">I", len(data)) + name + data + struct.pack(">I", zlib.crc32(name + data))
    save("height.png", b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", side, side, 16, 0, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(rows)) + chunk(b"IEND", b""))
