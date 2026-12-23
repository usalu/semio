"""⏪️ Compares the source folders of crates in cargo metadata files with one fleet machine and lists files missing or older here. Read-only."""
import concurrent.futures
import glob
import json
import os
import subprocess
import sys
import time

SKIP = ("node_modules", "target", ".cache", "🤖️generated")


def folders(metadata_files):
    root, found = os.getcwd(), set()
    for name in metadata_files:
        for package in json.load(open(name))["packages"]:
            if package["source"]:
                continue
            found.add(os.path.relpath(os.path.dirname(package["manifest_path"]), root))
            for target in package["targets"]:
                source = os.path.relpath(os.path.dirname(target["src_path"]), root)
                for folder, names, _ in os.walk(source):
                    names[:] = [n for n in names if n not in SKIP]
                    found.add(folder)
    return sorted(f for f in found if not f.startswith(".."))


def call(origin, folders):
    environment = {**os.environ, "SEMIO_LANGUAGE": "en", "SEMIO_OFFLOAD": "never"}
    rows, rest = [], folders
    while rest:
        run = subprocess.run(["repo", "fleet", "mesh", "call", origin, "listing", "--input=-", "--json"], input=json.dumps({"dirs": rest}, ensure_ascii=False).encode(), capture_output=True, env=environment)
        result = json.loads(run.stdout)["result"]
        rows += result["rows"]
        assert len(result["rest"]) < len(rest), "no progress"
        rest = result["rest"]
    return rows


def main():
    origin, output, metadata = sys.argv[1], sys.argv[2], sys.argv[3:]
    todo, seen, missing, older = folders(metadata), set(), [], []
    while todo:
        seen.update(todo)
        batches, following = [todo[i:i + 400] for i in range(0, len(todo), 400)], set()
        print(f"{time.strftime('%H:%M:%S')} {len(todo)} folders in {len(batches)} calls", flush=True)
        with concurrent.futures.ThreadPoolExecutor(2) as pool:
            for rows in pool.map(lambda batch: call(origin, batch), batches):
                for row in rows:
                    for name, kind, size, modified, *_ in row.get("entries") or []:
                        path = f"{row['dir']}/{name}"
                        if kind == "d":
                            if name not in SKIP and not os.path.isdir(path) and path not in seen:
                                following.add(path)
                        elif not os.path.exists(path):
                            missing.append(path)
                        elif os.path.getsize(path) != size and os.path.getmtime(path) * 1000 < modified:
                            older.append(path)
        todo = sorted(following)
    json.dump({"origin": origin, "at": time.strftime("%H:%M:%S"), "missing": sorted(missing), "older": sorted(older)}, open(output, "w"), ensure_ascii=False, indent=1)
    print(f"{len(seen)} folders compared, {len(missing)} files missing here, {len(older)} older here with another size")


main()
