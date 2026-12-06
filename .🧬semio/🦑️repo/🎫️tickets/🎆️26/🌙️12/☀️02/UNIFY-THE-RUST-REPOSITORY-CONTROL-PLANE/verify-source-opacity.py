"""🔬 Independently derive the opaque paths from the canonical schemas and compare fixture expectations."""
import json,re,sys
from pathlib import Path
root=Path.cwd();t=Path(__file__).parent
base=next(Path(x) for x in (t/"query-export-release-materials.txt").read_text().splitlines() if "🚶️walk/📋️inventory" in x).parents[2]
read=lambda p:json.loads(p.read_bytes())
dirs=set(read(base.parent/"📚️library/⚡️caching/🔣️policy.json")["generatedDirectories"])
preserve=read(root/"🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🧬️schema/🔣️.json")["definitions"]["RelativePreservationProtocol"]["const"]
retire=read(base.parent/"📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧹️retirement/🧬️schema/🔣️.json")["definitions"]["Policy"]["const"]
marker=re.compile("(?:"+"|".join(map(re.escape,[preserve["capsulePrefix"],retire["markerPrefix"]]))+")[0-9a-f]{"+str(preserve["capsuleDigestHex"])+"}")
def opaque(path):
    return any(part in dirs or marker.fullmatch(part) for part in path.split("/"))
fixture=read(next(base.rglob("source-opacity.json")))
for key,paths in fixture.items():
    for path in paths:assert opaque(path)==(key=="excluded"),path
for row in read(next(base.rglob("🔬️unit-vectors.json")))["ignore"]:
    if opaque(row["path"]):assert row["structural"],row
print(sum(map(len,fixture.values())),"policy vectors")
