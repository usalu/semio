"""🧵 Tie a slice memory-growth attempt to its process owner's lifetime."""

import hashlib
import json
import zipfile
from pathlib import Path

generated = Path(__file__).parent / "🗑️generated"
path = (
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/"
    "🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs"
)
body = Path(path).read_bytes()
base = hashlib.sha256(body).hexdigest()
assert base == "412e25f930091817ee47626830c3846e7a3fa27994765a3fb57381ce69a71614"
replacements = (
    (b"let settled=false,vanished=false;", b"let settled=false,vanished=false,growthWait;"),
    (b"if(settled)return;settled=true;if(holding", b"if(settled)return;settled=true;growthWait?.abort();if(holding"),
    (b"const claim=stopped=>{claimedAt=now();", b"const claim=stopped=>{if(settled)return;claimedAt=now();"),
    (b"const waiting=new AbortController(),follow=()=>waiting.abort(signal.reason),expire=",
     b"const waiting=growthWait=new AbortController(),follow=()=>waiting.abort(signal.reason),expire="),
    (b'pauses.lift("growth");claim(false);growing=false;',
     b'growthWait=undefined;if(!settled){pauses.lift("growth");claim(false);growing=false;}'),
)
for original, replacement in replacements:
    assert body.count(original) == 1, original
    body = body.replace(original, replacement)

identity = "slice-growth-lifetime-dec12"
manifest = dict(version=1, id=identity, lane="agent",
                title="Cancel Memory Growth When Its Worker Finishes", bases={path: base}, deletes=[])
(generated / f"{identity}.mjs").write_bytes(body)
destination = generated / f"{identity}.zip"
with zipfile.ZipFile(destination, "x") as stage:
    for member, data in (("stage.json", json.dumps(manifest, ensure_ascii=False).encode()), ("tree/" + path, body)):
        stage.writestr(zipfile.ZipInfo(member), data, compress_type=zipfile.ZIP_DEFLATED)
print(hashlib.sha256(destination.read_bytes()).hexdigest())
