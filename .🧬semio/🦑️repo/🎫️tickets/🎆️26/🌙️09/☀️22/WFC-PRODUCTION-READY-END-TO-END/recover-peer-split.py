"""🧩️ Recover explicit missing authored files from peers with identical callers and file digests."""
import argparse
import base64
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
from pathlib import Path
import subprocess


def safe_path(root, value):
    """🗂️ Return a repository-relative path without accepting an external or indirect destination."""
    path = Path(value)
    if path.is_absolute() or ".." in path.parts or (root / path).resolve() != root / path:
        raise ValueError(f"Expected a direct repository-relative path: {value}")
    return path


def rows_for(peer, paths):
    """📦️ Read an explicit list of workspace files from the repository peer gate."""
    command = ["repo", "fleet", "mesh", "call", peer, "read", "--input=" + json.dumps({"paths": paths}, ensure_ascii=False)]
    response = subprocess.run(command, capture_output=True, check=True, text=True, timeout=30)
    receipt = json.loads(response.stdout)
    if not receipt["ok"] or receipt["result"]["rest"]:
        raise RuntimeError(f"Incomplete source receipt from {peer}")
    return {row["path"]: row for row in receipt["result"]["rows"]}


def digest(data):
    """🔎️ Match contents to the read-only peer receipt."""
    return hashlib.sha256(data).hexdigest()


def main():
    """📚️ Verify both source generations before installing any of the requested files."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--caller", action="append", required=True)
    parser.add_argument("--peer", nargs=2, metavar=("FIRST", "SECOND"), default=("g1-m10", "g1-m16"))
    parser.add_argument("--allow-missing-second", action="store_true", help="Allow an explicitly missing second copy after both caller receipts match")
    parser.add_argument("paths", nargs="+")
    args = parser.parse_args()
    if args.peer[0] == args.peer[1]:
        raise ValueError("Both source receipts must come from distinct peers")
    root = Path.cwd().resolve()
    for path in [*args.caller, *args.paths]:
        safe_path(root, path)
    names = list(dict.fromkeys([*args.caller, *args.paths]))
    with ThreadPoolExecutor(max_workers=2) as pool:
        first, second = list(pool.map(lambda peer: rows_for(peer, names), args.peer))
    for caller in args.caller:
        expected = digest(Path(caller).read_bytes())
        if first[caller].get("sha256") != expected or second[caller].get("sha256") != expected:
            raise ValueError(f"Caller differs on a source peer: {caller}")
    files = {}
    for name in args.paths:
        row = first[name]
        expected = row.get("sha256")
        absent = args.allow_missing_second and second[name].get("error") == "missing"
        if expected is None or (not absent and second[name].get("sha256") != expected):
            raise ValueError(f"Peers lack consistent bytes for: {name}")
        data = base64.b64decode(next(value for key, value in row.items() if "base64" in key.lower()), validate=True)
        path = Path(name)
        if digest(data) != expected or (path.exists() and path.read_bytes() != data):
            raise ValueError(f"Source read or destination differs for: {name}")
        files[path] = (expected, data)
    for path, (expected, data) in files.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        try:
            with path.open("xb") as file:
                file.write(data)
        except FileExistsError:
            if path.read_bytes() != data:
                raise
        print(f"{expected}  {path}")


if __name__ == "__main__":
    main()
