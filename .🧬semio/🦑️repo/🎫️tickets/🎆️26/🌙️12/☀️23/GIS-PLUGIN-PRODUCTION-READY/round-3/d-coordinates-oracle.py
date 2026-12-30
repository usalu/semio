"""🔮️ Reads the coordinate fixture of the map place lookup with an independent token reader and compares. Usage: python3 -I d-coordinates-oracle.py <fixture>"""
import json, re, sys


def read(text):
    source = text.strip().upper().translate(str.maketrans({"′": "'", "’": "'", "″": '"', "”": '"'}))
    if "." not in source and (";" in source or len(re.findall(r"\d,\d", source)) == 2 and len(source.split()) >= 2):
        source = re.sub(r"(\d),(\d)", r"\1.\2", source)
    source = source.replace(",", " ").replace(";", " ")
    if re.search(r"[^0-9NSEWO.+\-°'\"\s/]", source):
        return None
    tokens = re.findall(r"[NSEWO]|[+-]?\d+(?:\.\d+)?[°'\"]?", source)
    letters = [t for t in tokens if t in "NSEWO"]
    if len(letters) not in (0, 2):
        return None
    prefix = bool(letters) and tokens[0] in "NSEWO"
    axes, current, letter = [], [], None
    for token in tokens:
        if token in "NSEWO":
            if prefix:
                if current:
                    axes.append((letter, current))
                    current = []
                letter = token
            else:
                axes.append((token, current))
                current = []
        elif current and not letters and not token.endswith(("'", '"')):
            axes.append((None, current))
            current = [token]
        else:
            current.append(token)
    if current:
        axes.append((letter, current))
    if len(axes) != 2:
        return None
    values = []
    for letter, parts in axes:
        if not parts or len(parts) > 3 or (letter and parts[0][0] in "+-"):
            return None
        numbers = [float(p.rstrip("°'\"")) for p in parts]
        if len(parts) > 1 and (not parts[0].endswith("°") or "." in parts[0] or numbers[1] >= 60):
            return None
        if len(parts) > 2 and (numbers[2] >= 60 or "." in parts[1]):
            return None
        size = sum(abs(n) / 60 ** i for i, n in enumerate(numbers))
        negative = letter in ("S", "W") if letter else parts[0].startswith("-")
        values.append((None if not letter else letter in "NS", -size if negative else size))
    (a_lat, a), (b_lat, b) = values
    if a_lat is not None and a_lat == b_lat:
        return None
    lat, lon = (b, a) if a_lat is False else (a, b)
    return [lon, lat] if abs(lat) <= 90 and abs(lon) <= 180 else None


failed = 0
cases = json.load(open(sys.argv[1], encoding="utf-8"))["coordinates"]
for case in cases:
    got, want = read(case["text"]), case["at"]
    if (got is None) != (want is None) or got and any(abs(g - w) > 1e-9 for g, w in zip(got, want)):
        failed += 1
        print("differs", case["text"], got, want)
print(len(cases) - failed, "of", len(cases), "agree")
sys.exit(1 if failed else 0)
