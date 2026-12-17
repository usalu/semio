"""🧷 Stage a bounded ASCII conversion on the exact typed download candidate."""
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED
from hashlib import sha256
import json

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
source = generated / "wgpu-typed-download-retirement-quote-dec14.zip"
assert sha256(source.read_bytes()).hexdigest() == "5174cfc6a42921a30deb3ef4255c126b2669ab13e36c25df6cebef71145e59fc"
with ZipFile(source) as archive:
    data = {name: archive.read(name) for name in archive.namelist()}
manifest = json.loads(data.pop("stage.json"))
path, = [name for name in manifest["bases"] if name.endswith("/📤️SegmentedDownload/🟦️.ts")]
key = "tree/" + path
before = 'function asciiChunk(chunk: Uint8Array): string { let value = ""; for (const byte of chunk) { if (byte > 0x7f) throw new Error("segmented-download-base64-invalid"); value += String.fromCharCode(byte); } return value; }'
after = 'const asciiDecoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });\nfunction asciiChunk(chunk: Uint8Array): string { for (let i = 0; i < chunk.length; i++) if (chunk[i] > 0x7f) throw new Error("segmented-download-base64-invalid"); return asciiDecoder.decode(chunk); }'
text = data[key].decode()
assert text.count(before) == 1
data[key] = text.replace(before, after).encode()
manifest["outputs"][path] = sha256(data[key]).hexdigest()
data["stage.json"] = json.dumps(manifest, ensure_ascii=False, indent=2).encode()
target = generated / "wgpu-typed-download-base64-text-dec14.zip"
assert not target.exists()
with ZipFile(target, "w", ZIP_DEFLATED) as archive:
    for name, value in data.items():
        archive.writestr(name, value)
print(target, sha256(target.read_bytes()).hexdigest())
