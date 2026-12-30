"""🔮️ Independent oracle of the unconfirmed-claim rows: derives them from the shared fixture with the Python standard library alone.

Run: python3 -I 🐍️.py"""
import json
import pathlib

FIXTURE = json.loads((pathlib.Path(__file__).resolve().parent / "🔣️.json").read_text(encoding="utf8"))
TEXT = {
    "en": ("Not confirmed by the claim store: {}", "{}  {}  waiting {}", "{} wanted {}, held by {} at {}"),
    "de": ("Vom Beanspruchungsspeicher nicht bestätigt: {}", "{}  {}  wartet {}", "{} wollte {}, gehalten von {} bei {}"),
}

for language, (head, waiting, refused) in TEXT.items():
    rows = [head.format(len(FIXTURE["unconfirmed"]))]
    for claim in FIXTURE["unconfirmed"]:
        if "heldBy" in claim:
            rows.append(refused.format(claim["agent"], claim["path"], claim["heldBy"], claim["heldPath"]))
        else:
            seconds = (FIXTURE["nowMs"] - claim["sinceMs"]) // 1000
            rows.append(waiting.format(claim["path"], claim["agent"], f"{seconds} s") + "".join(f"  {claim[key]}" for key in ("ticket", "note") if key in claim))
    assert rows == FIXTURE["rows"]["claims-unconfirmed"][language], (language, rows)
print("2 languages agree / 2 Sprachen stimmen überein")
