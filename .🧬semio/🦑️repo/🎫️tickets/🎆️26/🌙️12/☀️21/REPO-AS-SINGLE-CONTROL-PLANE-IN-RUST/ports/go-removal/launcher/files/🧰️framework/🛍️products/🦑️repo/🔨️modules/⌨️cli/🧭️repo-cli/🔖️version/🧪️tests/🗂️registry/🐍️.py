"""🐍️ Independent oracle of distribution selection, release agreement and the registry schema shape."""
import hashlib
import json
import pathlib
import sys

MODULES = pathlib.Path(__file__).resolve().parents[5]


def read(path):
    """📖️ One JSON document below the repository modules."""
    return json.loads((MODULES / path).read_text(encoding="utf-8"))


def select(runtime, platform, arch, musl):
    """🎯️ The pinned distribution of one host, None for an unknown one."""
    libc = "musl" if musl else "gnu"
    return next((row for row in runtime["distributions"] if (row["platform"], row["arch"]) == (platform, arch) and row["libc"] in ("any", libc)), None)


def shape(value):
    """🧬️ The schema without its prose."""
    if isinstance(value, dict):
        return {key: shape(entry) for key, entry in value.items() if key not in ("description", "$comment")}
    return [shape(entry) for entry in value] if isinstance(value, list) else value


runtime = read("🚀️launcher/🗂️registry/🔣️.json")["runtimes"]["bun"]
cases = read("🚀️launcher/🧫️fixtures/🔣️.json")
release = read("📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🟦️bun/🧬️schema/🔣️.json")["definitions"]["Release"]["const"]
failed = [row for row in cases["selection"] if (select(runtime, row["platform"], row["arch"], row["musl"]) or {}).get("archive") != row["archive"]]
for row in release["distributions"]:
    pinned = select(runtime, row["platform"], row["arch"], row["musl"]) or {}
    failed += [row] if any(pinned.get(field) != row[field] for field in ("archive", "bytes", "sha256")) else []
if (runtime["version"], runtime["download"]["base"], len(runtime["distributions"])) != (release["version"], release["release"], len(release["distributions"])):
    failed.append("release")
if runtime["launch"]["environment"] != cases["cacheIsolation"]["launchEnvironment"]:
    failed.append("launchEnvironment")
text = json.dumps(shape(read("🚀️launcher/🗂️registry/🧬️schema/🔣️.json")), sort_keys=True, separators=(",", ":"), ensure_ascii=False)
if hashlib.sha256(text.encode()).hexdigest() != cases["registryShape"]["schemaDigest"]:
    failed.append("registryShape")
print(json.dumps(failed, ensure_ascii=False))
sys.exit(1 if failed else 0)
