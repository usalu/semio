"""🧷️ Adds TypeScript and JSON files that code here imports but that were never published, with the newest bytes any machine holds.

Usage: python3 fill-missing-imports.py <log.tsv>
Only adds files that do not exist here; generated files are left to the build.
"""
import base64, hashlib, json, os, re, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor

ORIGINS = ["g1-server"] + [f"g1-m{n:02d}" for n in (4, 5, 7, 8, 10, 11, 15, 18, 21, 22)]
ROOTS = ["🧰️framework", "✏️s/🔌️plugins/🀄️wfc", "🌎️hub/🧩️compositions/🀄️wfc", "✏️s/🧑‍💻dev"]
SKIPPED = {"target", "node_modules", "dist", ".git", "🗑️generated", "🤖️generated"}
IMPORT = re.compile(r"""(?:^|\n)\s*(?:import|export)\b[^;'"]*?(?:from\s*)?["'](\.{1,2}/[^"'\n]+\.(?:ts|tsx|json))["']""")
ENVIRONMENT = {**os.environ, "SEMIO_LANGUAGE": "en", "SEMIO_OFFLOAD": "never"}


def missing():
    found = {}
    for root in ROOTS:
        for folder, folders, files in os.walk(root):
            folders[:] = [name for name in folders if name not in SKIPPED]
            for name in files:
                if name.endswith((".ts", ".tsx")):
                    path = f"{folder}/{name}"
                    with open(path, encoding="utf-8", errors="replace") as file:
                        targets = IMPORT.findall(file.read())
                    for target in (os.path.normpath(os.path.join(folder, each)) for each in targets):
                        if not os.path.exists(target) and "🤖️generated" not in target:
                            found.setdefault(target, path)
    return found


def read(origin, paths):
    call = ["repo", "fleet", "mesh", "call", origin, "read", "--input=-", "--json"]
    try:
        answer = subprocess.run(call, input=json.dumps({"paths": paths}, ensure_ascii=False).encode(), capture_output=True, env=ENVIRONMENT, timeout=60)
        return [(origin, row) for row in json.loads(answer.stdout)["result"]["rows"] if row.get("base64") is not None]
    except (subprocess.TimeoutExpired, ValueError, KeyError):
        return []


def main():
    log = sys.argv[1]
    for _ in range(5):
        paths = list(missing())
        with ThreadPoolExecutor(6) as pool:
            rows = [row for answer in pool.map(lambda origin: read(origin, paths), ORIGINS) for row in answer] if paths else []
        newest = {}
        for origin, row in rows:
            if row["mtimeMs"] > newest.get(row["path"], (None, {"mtimeMs": 0}))[1]["mtimeMs"]:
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
    for path, importer in missing().items():
        print("on no machine that answered:", path[-90:], "<-", importer[-60:])


main()
