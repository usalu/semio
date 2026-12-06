"""🧾 Summarize first-party artifacts compiled or reused by a sealed Cargo build."""
import json, sys
from pathlib import Path
from urllib.parse import unquote, urlparse
cut, log = map(Path, sys.argv[1:3])
compiled, reused, outside = [], [], []
registries = 0
finished = []
executables = []
for line in log.open(errors="replace"):
    if not line.startswith("{"):
        continue
    try:
        row = json.loads(line)
    except ValueError:
        continue
    if row.get("reason") == "build-finished":
        finished.append(row.get("success"))
    if row.get("reason") != "compiler-artifact":
        continue
    package = row["package_id"]
    if not package.startswith("path+file:"):
        registries += 1
        continue
    source = Path(unquote(urlparse(package.removeprefix("path+")).path))
    if not source.is_relative_to(cut.resolve()):
        outside.append(str(source))
    if row["target"]["name"] == "repo" and "bin" in row["target"]["kind"] and row.get("executable"):
        executables.append(row["executable"])
    group = reused if row["fresh"] else compiled
    group.append(row["target"]["name"])
print(json.dumps(dict(compiled=len(compiled),reused=len(reused),registry=registries,outside=outside,
                      reusedFirstParty=sorted(reused), finished=finished, repoExecutables=executables), indent=2))
if not compiled or outside or finished != [True] or ("--require-rebuilt" in sys.argv and (reused or len(executables) != 1)):
    sys.exit(1)
