import json, re
from pathlib import Path
fixture=Path("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️simulation-session/🌦️weather/🌧️station-blank.json")
law=json.loads(fixture.read_text())
for case in law["cases"]:
    raw=case["text"].encode("utf-8")[:case["limit"]]
    prefix=re.match(rb"(?:\r?\n)*", raw).group()
    assert len(prefix)==case["bytes"]
    assert prefix.count(b"\n")==case["lines"]
annual=Path("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🌦️denver-tmy/🌦️.epw").read_bytes()
short=b"\n".join(annual.splitlines()[:10])+b"\n"
tail=law["maximumBytes"]-len(short)
assert tail>0 and len(short)+tail==law["maximumBytes"]
pages=(tail+1023)//1024
print(f"neutral cases={len(law['cases'])} 8MiB tail={tail} blank lines; <= {pages+1} borrowed 1024-byte pages")
