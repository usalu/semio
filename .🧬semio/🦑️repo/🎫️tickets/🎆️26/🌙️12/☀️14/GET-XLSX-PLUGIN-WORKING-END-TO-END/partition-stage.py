"""✂️ Cuts a stage into two changesets that each stay below the entry limit of `repo land`: the XLSX artifact and everything else. The originals are written by content hash (`base/<sha256>`, what `--rebase` reads), and both parts name each other in `together`, so neither lands alone. Usage: partition-stage.py <stage>"""
import hashlib, json, os, shutil, sys


def digest(path):
    with open(path, "rb") as handle:
        return hashlib.sha256(handle.read()).hexdigest()


def original(stage, path, expected):
    for candidate in (f"{stage}/base/{path}", f"{stage}/base/{expected}"):
        if os.path.isfile(candidate) and digest(candidate) == expected:
            return candidate
    sys.exit(f"no original with sha256 {expected} for {path}")


stage = sys.argv[1].rstrip("/")
artifact = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/"
with open(f"{stage}/stage.json", encoding="utf-8") as handle:
    record = json.load(handle)
name = os.path.basename(stage)
for suffix, other, belongs in (("shared", "xlsx", lambda path: not path.startswith(artifact)), ("xlsx", "shared", lambda path: path.startswith(artifact))):
    target = f"{stage}-{suffix}"
    shutil.rmtree(target, ignore_errors=True)
    os.makedirs(f"{target}/base")
    count = 0
    for folder, _, names in os.walk(f"{stage}/tree"):
        for file in names:
            path = os.path.relpath(os.path.join(folder, file), f"{stage}/tree")
            if belongs(path):
                os.makedirs(os.path.dirname(f"{target}/tree/{path}"), exist_ok=True)
                shutil.copy2(f"{stage}/tree/{path}", f"{target}/tree/{path}")
                count += 1
    part = dict(record, id=f"{name}-{suffix}", together=[f"{name}-{other}"], bases={path: value for path, value in record["bases"].items() if belongs(path)})
    if suffix == "xlsx":
        part["after"] = [f"{name}-shared"]
    part["deletes"] = [path for path in record.get("deletes", []) if belongs(path)]
    for path, value in part["bases"].items():
        if value is not None:
            shutil.copy2(original(stage, path, value), f"{target}/base/{value}")
    with open(f"{target}/stage.json", "w", encoding="utf-8") as handle:
        json.dump(part, handle, ensure_ascii=False, indent=1)
    print(suffix, count, "files", len(part["bases"]), "bases", len(part["deletes"]), "deletes")
