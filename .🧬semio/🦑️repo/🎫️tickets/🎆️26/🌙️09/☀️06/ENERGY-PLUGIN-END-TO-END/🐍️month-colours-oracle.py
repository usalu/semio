"""🗓️ Independent expectation for the month colouring: SQLite takes monthly differences and scales, struct writes the wire image."""
import json, sqlite3, struct, sys

START, HOURS = (2007, 1, 1), 1416
PERIODS = [(2007, 1), (2007, 2)]
FACES = [(7, [[10.0, 1.0, 0.0, 5.0], [30.0, 1.5, 0.0, 9.0]]), (3, [[2.0, 0.5, 8.0, 0.0], [6.0, 4.5, 24.0, 0.0]])]
OPAQUE, WINDOWS, SLOTS = 1, 1, 13
BANDS = ["#1d4ed8", "#2563eb", "#0ea5e9", "#22c55e", "#eab308", "#f97316", "#ef4444", "#b91c1c"]

db = sqlite3.connect(":memory:")
db.execute("CREATE TABLE cumulative(face INT, period INT, field INT, kwh REAL)")
db.executemany("INSERT INTO cumulative VALUES(?,?,?,?)", [(face, period, field, kwh) for face, (_, months) in enumerate(FACES) for period, values in enumerate(months) for field, kwh in enumerate(values)])
db.execute("CREATE VIEW monthly AS SELECT face, period, field, kwh - LAG(kwh, 1, 0.0) OVER (PARTITION BY face, field ORDER BY period) AS kwh FROM cumulative")
bounds = [list(db.execute("SELECT MIN(kwh), MAX(kwh) FROM monthly WHERE field=?", (field,)).fetchone()) for field in range(4)]
monthly = [[[row[0] for row in db.execute("SELECT kwh FROM monthly WHERE face=? AND period=? ORDER BY field", (face, period))] for period in range(2)] for face in range(2)]

def band(field, value):
    low, high = bounds[field]
    return 0 if high <= low else min(7, int((value - low) / (high - low) * 8))

colors = [[[BANDS[band(field, monthly[face][period][field])] for face in range(2)] for period in range(2)] for field in range(4)]

image = bytearray(b"ESF2" + struct.pack("<II", OPAQUE, WINDOWS) + bytes(64))
for identifier, months in FACES:
    image += struct.pack("<I4f4B", identifier, *months[-1], 0, 0, 0, 0)
ledger = bytearray(64)
ledger[:4] = b"ERS1"
struct.pack_into("<5I", ledger, 8, HOURS, HOURS, *START)
struct.pack_into("<2I", ledger, 52, len(FACES), 64)
for low, high in bounds:
    ledger += struct.pack("<2d", low, high)
for _, months in FACES:
    for slot in range(SLOTS):
        ledger += struct.pack("<4f", *(months[slot] if slot < len(months) else [0.0] * 4))
image += ledger

def number(value, locale):
    text = f"{value:.1f}"
    return text.replace(".", ",") if locale == "de" else text

names = {"en": (["January", "February"], "Conduction loss", "Whole run"), "de": (["Januar", "Februar"], "Wärmeleitungsverlust", "Gesamter Lauf")}
law = {
    "periods": PERIODS,
    "ids": [identifier for identifier, _ in FACES],
    "monthly": monthly,
    "bounds": bounds,
    "colors": colors,
    "missingId": 99,
    "locales": {locale: {"wholeRun": whole, "periods": months, "captions": [f"{field} · {month} · {number(bounds[0][0], locale)} – {number(bounds[0][1], locale)} kWh" for month in months]} for locale, (months, field, whole) in names.items()},
    "imageHex": image.hex(),
}
with open(sys.argv[1], "w", encoding="utf-8") as target:
    json.dump(law, target, ensure_ascii=False, separators=(",", ":"))
    target.write("\n")
print(bounds, colors[0], len(image))
