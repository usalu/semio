"""🔍️ Shows, for repo-relative paths, the version in the page stage, the live tree and each fleet machine (size, modification time) and whether stage and live hold the same bytes, so a mismatched pair can be resolved by reading both sides. Usage: stage-compare.py <path> [<path> ...]   Env: ORIGINS=g1-m17,g1-m21,g1-server"""
import datetime, importlib.util, os, pathlib, sys

spec = importlib.util.spec_from_file_location("lay", pathlib.Path(__file__).with_name("stage-frontend.py"))
lay = importlib.util.module_from_spec(spec)
spec.loader.exec_module(lay)
origins = os.environ.get("ORIGINS", "g1-m17,g1-m21,g1-server").split(",")
stamp = lambda ms: datetime.datetime.fromtimestamp(ms / 1000).strftime("%m-%d %H:%M")
for path in sys.argv[1:]:
    folder, name = path.rsplit("/", 1)
    line = [path[-70:]]
    for label, root in (("stage", lay.STAGE), ("live", lay.LIVE)):
        file = root / path
        line.append(f"{label} {file.stat().st_size} {stamp(file.stat().st_mtime * 1000)}" if file.is_file() else f"{label} -")
    if (lay.STAGE / path).is_file() and (lay.LIVE / path).is_file():
        line.append("same" if (lay.STAGE / path).read_bytes() == (lay.LIVE / path).read_bytes() else "DIFF")
    for origin in origins:
        rows = lay.call(origin, "listing", {"dirs": [folder]})["rows"]
        entry = next((dict((n, (s, c)) for n, k, s, c, *_ in row.get("entries", []) if k == "f").get(name) for row in rows), None)
        line.append(f"{origin} {entry[0]} {stamp(entry[1])}" if entry else f"{origin} -")
    print(" | ".join(line))
