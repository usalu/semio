"""🔮️ Independent standard-library oracle of the namespace gate for scripts: it computes each outcome from the vector alone."""

import json
import posixpath
import sys

ACCOUNT = {
    "darwin": (None, ("Library", "Application Support"), "HOME"),
    "linux": ("XDG_DATA_HOME", (".local", "share"), "HOME"),
    "win32": ("LOCALAPPDATA", ("AppData", "Local"), "USERPROFILE"),
}


def entry_directory(platform, environment):
    """📂️ The boot program directory of one account, or None when no absolute one is named."""
    directory = environment.get("SEMIO_FLEET_ENTRY_DIR")
    if not directory:
        variable, fallback, home = ACCOUNT[platform]
        base = environment.get(variable) if variable else None
        if not base:
            if not environment.get(home):
                return None
            base = posixpath.join(environment[home], *fallback)
        directory = posixpath.join(base, "semio", "fleet", "entry")
    return posixpath.normpath(directory) if posixpath.isabs(directory) else None


def outcome(row):
    """⚖️ What the launcher does with the script of one vector."""
    if row["namespace"] == "usable":
        return "handedOff"
    if row["namespace"] == "dangling":
        return "namespaceDangling"
    refusal = "namespaceForeignState" if row["namespace"] == "foreign" else "namespaceUnusable"
    script = row["script"]
    bundled = (
        posixpath.isabs(script)
        and posixpath.normpath(script) == script
        and posixpath.dirname(script) == entry_directory(row["platform"], row["environment"])
        and script in row["files"]
        and script not in row.get("links", {})
    )
    return "handedOff" if bundled and row["namespace"] == "outside" else refusal


with open(sys.argv[1], encoding="utf-8") as source:
    rows = json.loads(source.read().replace("{box}", "/box"))
json.dump({row["id"]: outcome(row) for row in rows}, sys.stdout)
