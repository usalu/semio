"""🧰 Lays every conflict of `🗑️generated/merge-plan.json` out as `🗑️generated/conflicts/<nn>/` with `local`, `base`, `fleet` (the checkout the plan saw), `diff3` (the staged merge) and `path.txt`, and `🗑️generated/conflicts/index.tsv`, so each conflict can be resolved into `resolved` beside them without touching the checkout."""
import json, os, subprocess, sys

worktree = "/Users/ueli/Documents/semio"
generated = os.path.join(sys.argv[1], "🗑️generated")
env = dict(os.environ, GIT_OPTIONAL_LOCKS="0")
plan = json.load(open(os.path.join(generated, "merge-plan.json")))
rows = json.load(open(os.path.join(generated, "reconcile.json")))
rows = rows if isinstance(rows, list) else rows["paths"]
source = {row["path"]: row["sources"][0][1] for row in rows if row["verdict"] == "local-work"}
index = []
for number, row in enumerate([row for row in plan if row["action"] == "conflict"], 1):
    folder = os.path.join(generated, "conflicts", f"{number:02d}")
    os.makedirs(folder, exist_ok=True)
    base = subprocess.run(["git", "--no-optional-locks", "cat-file", "blob", row["base"][4:]], capture_output=True, cwd=worktree, env=env).stdout
    files = {"local": open(source[row["path"]], "rb").read(), "base": base, "fleet": open(os.path.join(worktree, row["path"]), "rb").read(), "diff3": open(os.path.join(generated, "merge", row["path"]), "rb").read(), "path.txt": row["path"].encode() + b"\n"}
    for name, data in files.items(): open(os.path.join(folder, name), "wb").write(data)
    index.append(f'{number:02d}\t{row["checkout"]}\t{row["path"]}')
open(os.path.join(generated, "conflicts", "index.tsv"), "w").write("\n".join(index) + "\n")
print(len(index), "conflicts laid out")
