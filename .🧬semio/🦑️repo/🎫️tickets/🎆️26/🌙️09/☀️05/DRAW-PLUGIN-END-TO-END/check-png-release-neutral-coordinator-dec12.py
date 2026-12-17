"""🎟️ Exercise the coordinator PNG URI against the earlier release vectors."""

import base64
import hashlib
import json
import zipfile
from pathlib import Path


ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
source = ticket / "check-png-owned-coordinator-dec12.py"
text = source.read_text()
archive = generated / "draw-release-verification-dec12.zip"
with zipfile.ZipFile(archive) as release:
    name = next(name for name in release.namelist() if name.endswith("🎟️uri/🧪️tests/🔣️.json"))
    cases = json.loads(release.read(name))["cases"]
assert len(cases) == 12
fixtures = []
for case in cases:
    size, body, fuel = (case[field] for field in ("size", "body", "fuel"))
    data = bytes((index * 17 + 3) & 255 for index in range(size))
    expected = base64.b64encode(data)
    assert len(expected) == case["encodedLength"]
    assert hashlib.sha256(expected).hexdigest() == case["sha256"]
    assert "encoded" not in case or expected.decode() == case["encoded"]
    data_literal = ",".join(map(str, data))
    uri = "data:image/png;base64," + expected.decode()
    fixtures.append(f'(&[{data_literal}],"{uri}",{body},{fuel})')

start = text.index("fixtures=[]\n")
end = text.index("(out/'proof.rs')",start)
literal = "const FIXTURES:&[(&[u8],&str,usize,u64)]=&[" + ",".join(fixtures) + "];\n"
text = text[:start] + f"head+={literal!r}\n" + text[end:]


def replace(old, new):
    global text
    assert text.count(old) == 1, old
    text = text.replace(old, new)


replace("out=g/'owned-coordinator-proof'", "out=g/'owned-release-neutral'")
replace("PagedPngUriWork::new(PagedBytes{bytes},30000)", "PagedPngUriWork::new(PagedBytes{bytes},1<<20)")
replace("for (data,expected) in FIXTURES", "for &(data,expected,body,fuel) in FIXTURES")
replace("for &page in if data.len()==8193{&[2,4096][..]}else{&[2][..]} {for (items,work) in [(1,1),(1024,1024)]", "for page in [4096] {for (items,work) in [(1,fuel),(1024,1024)]")
replace("data.len()==8193{println!", "data.len()>=4095{println!")
pre, separator, tail = text.partition(" let data:Vec<u8>=(0..60)")
assert separator
assert pre.count("w.advance(4096,e)") == 2
assert pre.count("w.encoded_at,w.proof_output()") == 2
fast = "w.encoded_at,w.data.as_ref().unwrap().output.bytes.len()"
text = pre.replace("w.advance(4096,e)", "w.advance(body,e)").replace("w.encoded_at,w.proof_output()", fast) + separator + tail
exec(compile(text, str(source), "exec"), {"__file__": str(source)})
