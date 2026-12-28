"""📖️ Reads files from a machine over the mesh and gives a row for every path asked for, or nothing at all. The reply is turned into text piece by piece, which can damage an emoji in a path (U+FFFD); a damaged path would look like a file the machine does not have. So a reply counts only when its paths are exactly the ones asked for; the others are asked again, in the end one by one."""
import json
import os
import subprocess

os.environ["SEMIO_REPO_SELF_REINSTALL"] = "off"
REPO = os.path.expanduser("~/.local/share/semio/repo/g/f13dd8e56ed6eba9e05594ab897762c9965f540b17ab90b03841f32c0117909f/repo")


def call(machine, paths, timeout):
    try:
        done = subprocess.run([REPO, "fleet", "mesh", "call", machine, "read", "--json", "--language=en", "--input=" + json.dumps({"paths": paths}, ensure_ascii=False)], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, timeout=timeout).stdout.decode()
        return {row["path"]: row for row in json.loads(done[done.index("{"):])["result"]["rows"]}
    except Exception:
        return {}


def read(machine, paths, timeout=120, chunk=30):
    """📖️ `{path: row}` for all `paths`, or `None` when some path got no clean row in four turns of ever smaller questions."""
    rows, left = {}, list(dict.fromkeys(paths))
    for size in (chunk, chunk, max(1, chunk // 6), 1):
        for start in range(0, len(left), size):
            asked = left[start:start + size]
            rows.update({path: row for path, row in call(machine, asked, timeout).items() if path in asked})
        left = [path for path in left if path not in rows]
        if not left:
            return rows
    return None
