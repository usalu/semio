"""🧮️ Writes the synthetic elevation grids and overlays of the gisterrain alpine-valley and volcano examples."""
import json, math, pathlib

ASSETS = pathlib.Path(__file__).resolve().parents[8] / "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets"
SIDE = 49
RIVER = [[7.9000, 46.540], [7.9030, 46.553], [7.9085, 46.566], [7.9072, 46.579], [7.9092, 46.592], [7.9120, 46.606], [7.9105, 46.620]]
SUMMIT = (-16.6425, 28.2724)

def smooth(a, b, x):
    t = min(1.0, max(0.0, (x - a) / (b - a)))
    return t * t * (3 - 2 * t)

def noise(x, y):
    return math.sin(2.3 * x + 1.7 * y) * math.sin(1.1 * x - 2.9 * y) + 0.5 * math.sin(5.3 * x + 0.7) * math.sin(4.7 * y + 1.9)

def river_longitude(lat):
    for (x0, y0), (x1, y1) in zip(RIVER, RIVER[1:]):
        if y0 <= lat <= y1:
            return x0 + (x1 - x0) * (lat - y0) / (y1 - y0)
    return RIVER[-1][0]

def valley(lon, lat):
    x = (lon - river_longitude(lat)) * 111.32 * math.cos(math.radians(lat))
    y = (lat - 46.54) * 111.32
    floor = 910 - 15.0 * y
    wall = 720 * smooth(0.22, 0.75, abs(x))
    slope = (1050 if x > 0 else 850) * smooth(0.7, 3.2, abs(x))
    return floor + wall + slope + (130 * noise(x, y) + 45 * noise(3 * x, 3 * y)) * smooth(0.25, 1.4, abs(x))

def volcano(lon, lat):
    x = (lon - SUMMIT[0]) * 111.32 * math.cos(math.radians(lat))
    y = (lat - SUMMIT[1]) * 111.32
    r = math.hypot(x, y)
    cone = 2150 + 1950 * math.exp(-max(r, 0.45) / 2.0)
    crater = -170 * max(0.0, 1 - (r / 0.45) ** 2)
    gullies = 45 * math.cos(11 * math.atan2(y, x)) * smooth(0.5, 1.5, r) * math.exp(-r / 4.0)
    return cone + crater + gullies + 35 * noise(1.6 * x, 1.6 * y) * smooth(0.4, 1.2, r)

def grid(bounds, height):
    west, south, east, north = bounds
    rows = [[round(height(west + (east - west) * c / (SIDE - 1), south + (north - south) * r / (SIDE - 1))) * 1000 for c in range(SIDE)] for r in range(SIDE)]
    return '{\n  "bounds": %s,\n  "rowsMillimetres": [\n%s\n  ]\n}\n' % (json.dumps(bounds), ",\n".join("    " + json.dumps(row, separators=(",", ":")) for row in rows))

def scenery(origin, positions, routes, regions):
    return json.dumps({"projectOrigin": dict(zip(("lon", "lat"), origin)),
        "positions": [{"id": i, "lon": lon, "lat": lat, "label": label} for i, label, lon, lat in positions],
        "routes": [{"id": i, "label": label, "points": points} for i, label, points in routes],
        "regions": [{"id": i, "label": label, "points": points} for i, label, points in regions]}, ensure_ascii=False, indent=2) + "\n"

def note(title, subject):
    return f"# {title}\n\nA synthetic 49 × 49 WGS84 elevation grid modelled after {subject}. Rows start at the southwest corner and record integer millimetres rounded to whole metres. The heights are computed from an analytic landform and are not survey data; place names only locate the model. Regenerate with `generate-examples.py` in the ticket `GIS-PLUGIN-PRODUCTION-READY`.\n"

EXAMPLES = {
    "🏞️alpine-valley": (1.2, [7.87, 46.54, 7.95, 46.62], valley,
        [("p_lauterbrunnen", "Lauterbrunnen", 7.9091, 46.5935), ("p_stechelberg", "Stechelberg", 7.9022, 46.5480)],
        [("r_weisse_luetschine", "Weisse Lütschine", RIVER)],
        [("g_lauterbrunnen", "Lauterbrunnen", [[7.9055, 46.588], [7.9135, 46.588], [7.9140, 46.600], [7.9065, 46.600]])],
        note("Alpine valley", "the Lauterbrunnen valley: a flat floor between steep walls and higher shoulders")),
    "🌋️volcano-crater": (1.3, [-16.69, 28.23, -16.59, 28.31], volcano,
        [("p_pico_del_teide", "Pico del Teide", SUMMIT[0], SUMMIT[1]), ("p_la_rambleta", "La Rambleta", -16.6385, 28.2702)],
        [("r_montana_blanca", "Montaña Blanca – Pico del Teide", [[-16.6030, 28.2760], [-16.6130, 28.2725], [-16.6220, 28.2735], [-16.6300, 28.2700], [-16.6385, 28.2702], [-16.6425, 28.2724]])],
        [("g_crater", "La Caldereta", [[-16.6471, 28.2704], [-16.6425, 28.2683], [-16.6379, 28.2704], [-16.6379, 28.2744], [-16.6425, 28.2765], [-16.6471, 28.2744]])],
        note("Volcano crater", "the summit cone of Teide: a crater, radial gullies and a trail from Montaña Blanca")),
}

for name, (exaggeration, bounds, height, positions, routes, regions, text) in EXAMPLES.items():
    folder = ASSETS / name
    folder.mkdir(parents=True, exist_ok=True)
    origin = [round((bounds[0] + bounds[2]) / 2, 6), round((bounds[1] + bounds[3]) / 2, 6)]
    for file, content in (("🗣️.dsl.semio", f"semio gis.gisterrain.dsl v1\nexaggeration={exaggeration}\n"), ("🏔️elevation.json", grid(bounds, height)),
                          ("🌍️scenery.json", scenery(origin, positions, routes, regions)), ("🏔️elevation.md", text)):
        (folder / file).write_text(content, encoding="utf-8")
    values = [v / 1000 for row in json.loads((folder / "🏔️elevation.json").read_text())["rowsMillimetres"] for v in row]
    print(name, (folder / "🏔️elevation.json").stat().st_size, "bytes", min(values), max(values))
