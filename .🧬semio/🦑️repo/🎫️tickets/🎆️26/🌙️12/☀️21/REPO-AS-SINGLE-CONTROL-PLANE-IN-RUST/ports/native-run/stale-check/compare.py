"""Compares the producer's inferred inputs of one project's check with the files a tool reports having read.
Arguments: inputs JSON of producer-inputs.ts, file with one read path per line."""
import json, re, sys
data = json.load(open(sys.argv[1], encoding="utf-8"))
root, groups = data["root"], data["groups"]
workspace = "/Users/ueli/Documents/semio/"
named = ["default", "artifactSources", "artifactCommandSources"] if "role:artifact" else []
named = [name for name in (sys.argv[3].split(",") if len(sys.argv) > 3 else ["default", "artifactSources", "artifactCommandSources"])]
def expand(values, seen):
    for value in values:
        if isinstance(value, str) and value in groups:
            if value not in seen:
                seen.add(value)
                yield from expand(groups[value], seen)
        else:
            yield value
patterns = list(expand(named, set()))
def regex(glob):
    out, i = "", 0
    while i < len(glob):
        if glob.startswith("**/", i): out, i = out + "(?:.*/)?", i + 3
        elif glob.startswith("**", i): out, i = out + ".*", i + 2
        elif glob[i] == "*": out, i = out + "[^/]*", i + 1
        elif glob[i] == "{":
            end = glob.index("}", i); out, i = out + "(?:" + "|".join(map(re.escape, glob[i + 1:end].split(","))) + ")", end + 1
        else: out, i = out + re.escape(glob[i]), i + 1
    return re.compile(out + r"\Z")
positive, negative = [], []
for item in patterns:
    if isinstance(item, str):
        target = negative if item.startswith("!") else positive
        target.append(regex(item.lstrip("!").replace("{projectRoot}", root).replace("{workspaceRoot}/", "")))
read = sorted({line.strip().removeprefix(workspace) for line in open(sys.argv[2], encoding="utf-8") if line.startswith(workspace) and "node_modules" not in line})
missing = [path for path in read if not any(r.match(path) for r in positive) or any(r.match(path) for r in negative)]
print("patterns", len(patterns), "| repository files read", len(read), "| not among the inputs", len(missing))
for path in missing[:40]: print("  ", path)
