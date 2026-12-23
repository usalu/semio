"""🧩️ Adds source files that code here refers to but that were never published, with the newest bytes any machine holds.

Usage: python3 fill-missing-sources.py <log.tsv> <crate name part> <metadata.json...>
Only adds files that do not exist here. A file no machine holds is printed and left alone.
"""
import base64, hashlib, json, os, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ORIGINS = ["g1-server"] + [f"g1-m{n:02d}" for n in range(1, 23) if n != 20]
SCANNER = Path(__file__).with_name("missing-sources.py")
FALSE_POSITIVES = ("🌿️vcs/🌿️vcs/", "🌿️vcs/🪪️checkpoint-identity/", "🌊️flow/🗿️artifacts/🌊️flow/🚪️io/")
ENVIRONMENT = {**os.environ, "SEMIO_LANGUAGE": "en", "SEMIO_OFFLOAD": "never"}


def missing(metadata, part):
    found = set()
    for file in metadata:
        lines = subprocess.run([sys.executable, SCANNER, file, part], capture_output=True, text=True, check=True).stdout.splitlines()
        found |= {line.strip().split(" <- ")[0] for line in lines if " <- " in line}
    return sorted(path for path in found if not any(known in path for known in FALSE_POSITIVES) and not os.path.exists(path))


def read(origin, paths):
    call = ["repo", "fleet", "mesh", "call", origin, "read", "--input=-", "--json"]
    try:
        answer = subprocess.run(call, input=json.dumps({"paths": paths}, ensure_ascii=False).encode(), capture_output=True, env=ENVIRONMENT, timeout=60)
        return [(origin, row) for row in json.loads(answer.stdout)["result"]["rows"] if row.get("base64") is not None]
    except (subprocess.TimeoutExpired, ValueError, KeyError):
        return []


def main():
    log, part, metadata = sys.argv[1], sys.argv[2], sys.argv[3:]
    for _ in range(4):
        paths = missing(metadata, part)
        if not paths:
            break
        with ThreadPoolExecutor(6) as pool:
            rows = [row for answer in pool.map(lambda origin: read(origin, paths), ORIGINS) for row in answer]
        newest = {}
        for origin, row in rows:
            if row["path"] in paths and row["mtimeMs"] > newest.get(row["path"], (None, {"mtimeMs": 0}))[1]["mtimeMs"]:
                newest[row["path"]] = (origin, row)
        for path, (origin, row) in newest.items():
            content = base64.b64decode(row["base64"])
            assert hashlib.sha256(content).hexdigest() == row["sha256"], path
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "xb") as file:
                file.write(content)
            os.utime(path, (row["mtimeMs"] / 1000,) * 2)
            with open(log, "a", encoding="utf-8") as record:
                record.write(f"{origin}\t{row['sha256'][:12]}\t{path}\n")
            print("added", origin, time.strftime("%H:%M:%S", time.localtime(row["mtimeMs"] / 1000)), path[-110:])
        if not newest:
            break
    for path in missing(metadata, part):
        print("on no machine that answered:", path[-120:])


main()
