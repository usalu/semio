"""🔎️ Names the private files that this machine's mesh gate has handed to other machines, as far as its kept answers reach. Prints date, asking machine and file name, never content; changes nothing.
Nennt die privaten Dateien, die das Mesh-Gate dieses Rechners an andere Rechner ausgegeben hat, soweit die aufbewahrten Antworten reichen. Zeigt Datum, fragenden Rechner und Dateiname, nie den Inhalt; ändert nichts."""
import base64, datetime, json, os, re, sys

HOME = os.path.expanduser("~")
PLACES = {"darwin": "Library/Application Support/semio/fleet/mesh", "win32": "AppData/Local/semio/fleet/mesh"}
FOLDER = os.path.join(os.environ.get("SEMIO_FLEET_MESH_DIR") or os.path.join(HOME, PLACES.get(sys.platform, ".local/share/semio/fleet/mesh")), "gate-transcripts")
PART = re.compile(r"^(\.env.*|secrets?|machine\.json|keys\.json|authorized_keys|\.netrc|\.npmrc|id_(rsa|dsa|ecdsa|ed25519).*|.*\.(pem|key|p12|pfx|ppk|jks|keystore)|\d+-git-config)$", re.I)
HEAD = re.compile(rb"^(\xef\xbb\xbf)?(-----BEGIN ([A-Z0-9]+ )*PRIVATE KEY|---- BEGIN SSH2 .*PRIVATE KEY|PuTTY-User-Key-File-)")

def served(value):
    if isinstance(value, dict):
        if isinstance(value.get("base64"), str):
            names = [str(value[key]) for key in ("entry", "path", "name") if value.get(key)]
            if any(PART.match(part) for name in names for part in re.split(r"[\\/]", name)) or HEAD.match(base64.b64decode(value["base64"][:400] + "=" * (-len(value["base64"][:400]) % 4))):
                yield "/".join(names[:2] if value.get("entry") else names[:1])
        for inner in value.values(): yield from served(inner)
    elif isinstance(value, list):
        for inner in value: yield from served(inner)

files = sorted(name for name in os.listdir(FOLDER) if name.endswith(".json")) if os.path.isdir(FOLDER) else []
rows, times, unread = [], [], 0
for name in files:
    try:
        with open(os.path.join(FOLDER, name), encoding="utf-8") as handle: record = json.load(handle)
        times.append(record["atMs"])
        rows += [(record["atMs"], str(record["peer"]), path) for path in served(json.loads(record["stdout"]))]
    except Exception: unread += 1
day = lambda ms: datetime.datetime.fromtimestamp(ms / 1000).strftime("%Y-%m-%d %H:%M")
for at, peer, path in sorted(rows): print(day(at), peer, ascii(path)[1:-1] if any(ord(sign) < 32 for sign in path) else path)
print(f"found / gefunden: {len(rows)}; answers looked at / geprüfte Antworten: {len(times)}; unreadable / nicht lesbar: {unread}; reaching back to / reicht zurück bis: {day(min(times)) if times else '-'}")
