"""🔭️ Names the fleet machines that hold files this tree refers to but lacks. Read-only."""
import concurrent.futures
import json
import os
import re
import subprocess
import sys


def missing_manifests():
    roots = [("Cargo.toml", ""), ("🧰️framework/Cargo.toml", "🧰️framework/")]
    found = []
    for manifest, prefix in roots:
        text = open(manifest, encoding="utf-8").read()
        members = re.search(r"members\s*=\s*\[(.*?)\n\]", text, re.S)
        for member in re.findall(r'^\s*"([^"]+)"', members.group(1) if members else "", re.M):
            path = f"{prefix}{member}/Cargo.toml"
            if "*" not in member and not os.path.exists(path):
                found.append(path)
    return sorted(set(found))


def listing(origin, folders):
    environment = {**os.environ, "SEMIO_LANGUAGE": "en", "SEMIO_OFFLOAD": "never"}
    try:
        run = subprocess.run(
            ["repo", "fleet", "mesh", "call", origin, "listing", "--input=-", "--json"],
            input=json.dumps({"dirs": folders}, ensure_ascii=False).encode(),
            capture_output=True, timeout=240, env=environment,
        )
        return origin, json.loads(run.stdout)["result"]["rows"]
    except Exception as fault:
        return origin, f"{type(fault).__name__}: {fault}"[:160]


def main():
    paths = sys.argv[1:] or missing_manifests()
    if not paths:
        print("nothing missing")
        return
    print("\n".join(f"missing {path}" for path in paths))
    folders = sorted({os.path.dirname(path) for path in paths})
    origins = sorted(name for name in os.listdir("/Volumes/semio-store/v1/origins") if re.fullmatch(r"g\d+-(m\d+|server)", name) and name != "g1-m20")
    with concurrent.futures.ThreadPoolExecutor(3) as pool:
        for origin, rows in pool.map(lambda name: listing(name, folders), origins):
            if isinstance(rows, str):
                print(origin, "no answer", rows)
                continue
            held = {f"{row['dir']}/{entry[0]}" for row in rows for entry in row.get("entries") or []}
            print(origin, "holds", [path for path in paths if path in held] or "none", flush=True)


main()
