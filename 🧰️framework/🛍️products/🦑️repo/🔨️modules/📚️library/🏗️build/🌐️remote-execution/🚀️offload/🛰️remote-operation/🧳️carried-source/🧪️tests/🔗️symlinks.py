"""🔗️ Independently checks lexical link targets against the transport exclusions."""
import json, posixpath
from pathlib import Path

here = Path(__file__).parent
policy = json.loads((here.parent / "🧬️schema" / "🔣️.json").read_text(encoding="utf8"))["policy"]
rows = json.loads((here / "🔗️symlinks.json").read_text(encoding="utf8"))
def skip(row):
    target = posixpath.normpath(posixpath.join(posixpath.dirname(row["link"]), row["target"]))
    if target == ".." or target.startswith(("../", "/")):
        return False
    exclude = policy["exclude"]
    return (
        {"path": row["link"], "target": target} in exclude["advisoryAliases"]
        or any(part in exclude["names"] for part in target.split("/"))
        or any(target == path or target.startswith(path + "/") for path in exclude["paths"])
    )
print(json.dumps([skip(row) for row in rows]))

