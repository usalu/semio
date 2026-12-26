"""🔎️ Asks every reachable peer (read-only mesh verb) for some files and reports which of them hold the symbols:
find-symbol.py <out> <symbol,…> <origins,…> <path>…; a file holding a symbol lands under <out>/<origin>/."""
import base64, concurrent.futures, hashlib, json, pathlib, subprocess, sys

out, symbols, origins, paths = pathlib.Path(sys.argv[1]), sys.argv[2].split(","), sys.argv[3].split(","), sys.argv[4:]


def walk(value):
    if isinstance(value, dict):
        if "path" in value:
            yield value
        else:
            for child in value.values():
                yield from walk(child)
    elif isinstance(value, list):
        for child in value:
            yield from walk(child)


def ask(origin):
    run = subprocess.run(["repo", "--language=en", "fleet", "mesh", "call", origin, "read", "--input=" + json.dumps({"paths": paths}, ensure_ascii=False), "--json"], capture_output=True, text=True, timeout=200)
    try:
        entries = list(walk(json.loads(run.stdout)))
    except ValueError:
        return origin, None
    found = {}
    for entry in entries:
        for value in entry.values():
            if isinstance(value, str):
                try:
                    content = base64.b64decode(value, validate=True)
                except Exception:
                    continue
                if hashlib.sha256(content).hexdigest() == entry.get("sha256"):
                    held = [symbol for symbol in symbols if symbol.encode() in content]
                    if held:
                        target = out / origin / entry["path"]
                        target.parent.mkdir(parents=True, exist_ok=True)
                        target.write_bytes(content)
                        found[entry["path"]] = held
    return origin, found


with concurrent.futures.ThreadPoolExecutor(max_workers=6) as pool:
    for origin, found in pool.map(ask, origins):
        print(origin, "no answer" if found is None else {path.split("/")[-2] + "/" + path.split("/")[-1]: held for path, held in found.items()} or "none")
