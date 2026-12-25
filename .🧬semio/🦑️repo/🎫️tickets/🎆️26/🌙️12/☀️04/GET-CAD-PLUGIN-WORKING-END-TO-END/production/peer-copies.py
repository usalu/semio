"""👯️ Saves the copies other machines hold of existing files for a comparison; the worktree stays untouched. Usage: peer-copies.py <folder outside the worktree> <origin,…> <path>…"""
import base64, difflib, hashlib, json, os, subprocess, sys

os.environ["SEMIO_LANGUAGE"] = "en"
folder, origins, paths = sys.argv[1], sys.argv[2].split(","), sys.argv[3:]
os.makedirs(folder, exist_ok=True)
for origin in origins:
    try:
        answer = subprocess.run(["repo", "fleet", "mesh", "call", origin, "read", "--input=" + json.dumps({"paths": paths}), "--json"], capture_output=True, text=True, timeout=90).stdout
        rows = json.loads(answer)["result"]["rows"]
    except (subprocess.TimeoutExpired, ValueError, KeyError) as error:
        print(origin, "no answer", type(error).__name__)
        continue
    for row in rows:
        body = next((row[key] for key in ("base64", "bytesBase64", "content", "data") if isinstance(row.get(key), str)), None)
        if body is None:
            print(origin, row["path"][-60:], row.get("error"))
            continue
        data = base64.b64decode(body)
        digest = hashlib.sha256(data).hexdigest()
        target = os.path.join(folder, origin + "-" + hashlib.sha256(row["path"].encode()).hexdigest()[:8])
        open(target, "wb").write(data)
        mine = open(row["path"], "rb").read() if os.path.exists(row["path"]) else b""
        changes = [line for line in difflib.unified_diff(mine.decode("utf8", "replace").splitlines(), data.decode("utf8", "replace").splitlines(), lineterm="", n=0) if line[:1] in "+-" and line[:3] not in ("+++", "---")]
        print(origin, row["path"][-60:], digest[:12], "same" if mine == data else f"+{sum(line[0] == '+' for line in changes)} -{sum(line[0] == '-' for line in changes)}", target)
