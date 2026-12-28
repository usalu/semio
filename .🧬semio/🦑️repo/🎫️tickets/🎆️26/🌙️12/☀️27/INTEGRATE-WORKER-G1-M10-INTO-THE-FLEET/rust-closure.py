"""🧲️ Reads crates that are missing here from their author over the fleet mesh, with every manifest, module and included file they name, and writes them outside the tree. Usage: rust-closure.py <origin> <out folder> <Cargo.toml>..."""
import base64, json, os, re, subprocess, sys
origin, out, todo = sys.argv[1], sys.argv[2], sys.argv[3:]; seen = set(todo); absent = []
def read(paths):
    answer = subprocess.run(["repo", "fleet", "mesh", "call", origin, "read", "--input=" + json.dumps({"paths": paths}, ensure_ascii=False)], capture_output=True, text=True, env={**os.environ, "SEMIO_LANGUAGE": "en"})
    for row in json.loads(answer.stdout)["result"]["rows"]:
        if row.get("error"): absent.append((row["path"], row["error"])); continue
        yield row["path"], row["text"].encode() if row.get("text") is not None else base64.b64decode(row["base64"])
while todo:
    batch, todo = todo[:8], todo[8:]
    for path, data in read(batch):
        goal = os.path.join(out, path); os.makedirs(os.path.dirname(goal), exist_ok=True); open(goal, "wb").write(data); print(len(data), path)
        named = []
        if path.endswith(".toml"): named = [one + ("/Cargo.toml" if not one.endswith(".rs") else "") for one in re.findall(r'\bpath\s*=\s*"([^"]+)"', data.decode())]
        if path.endswith(".rs"):
            text = re.sub(r"^\s*//.*$", "", data.decode(), flags=re.M)
            named = re.findall(r'\bpath\s*=\s*"([^"]+\.rs)"', text) + re.findall(r'include(?:_str|_bytes)?!\(\s*"([^"]+)"', text)
        for one in named:
            target = os.path.normpath(os.path.join(os.path.dirname(path), one))
            if target not in seen and not os.path.exists(target): seen.add(target); todo.append(target)
print("ABSENT AT AUTHOR", absent)
