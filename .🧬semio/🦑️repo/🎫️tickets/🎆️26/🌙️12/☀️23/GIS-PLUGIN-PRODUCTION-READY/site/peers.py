"""🔭️ Shows which versions of files the fleet machines hold, to find the missing half of a change that has not replicated here. Reads only; --save writes each distinct version into a folder outside the repository. Usage (repo root): python3 peers.py [--save <folder>] [--find <text>] <path>…"""
import base64, concurrent.futures, hashlib, json, os, subprocess, sys, time
arguments, save, find = sys.argv[1:], None, None
while arguments and arguments[0] in ("--save", "--find"):
    option, value, *arguments = arguments
    save, find = (value, find) if option == "--save" else (save, value)
environment = {**os.environ, "SEMIO_LANGUAGE": "en"}
peers = [f"g1-m{number:02}" for number in range(1, 23) if number != 7] + ["g1-server"]
def read(peer):
    try:
        done = subprocess.run(["repo", "fleet", "mesh", "call", peer, "read", "--input=" + json.dumps({"paths": arguments}, ensure_ascii=False), "--json"], capture_output=True, text=True, env=environment, timeout=60)
        return peer, {row["path"]: row for row in json.loads(done.stdout)["result"]["rows"]}
    except Exception as error:
        return peer, None
with concurrent.futures.ThreadPoolExecutor(6) as pool:
    answers = dict(pool.map(read, peers))
print("no answer:", " ".join(peer for peer, rows in answers.items() if rows is None))
for path in arguments:
    here = hashlib.sha256(open(path, "rb").read()).hexdigest() if os.path.isfile(path) else None
    versions = {}
    for peer, rows in answers.items():
        row = (rows or {}).get(path, {})
        if "sha256" in row:
            versions.setdefault(row["sha256"], []).append((row.get("mtimeMs", 0), peer, row))
    print(path, "| here:", (here or "absent")[:8])
    for digest, holders in sorted(versions.items(), key=lambda item: -max(holder[0] for holder in item[1])):
        content = base64.b64decode(holders[0][2].get("base64", ""))
        print("  ", digest[:8], "HERE" if digest == here else "    ", time.strftime("%d. %H:%M", time.localtime(max(holder[0] for holder in holders) / 1000)), len(content), "bytes", "" if find is None else f"'{find}' ×{content.decode('utf8', 'replace').count(find)}", " ".join(holder[1] for holder in holders))
        if save:
            os.makedirs(save, exist_ok=True)
            open(os.path.join(save, digest[:8] + os.path.splitext(path)[1]), "wb").write(content)
