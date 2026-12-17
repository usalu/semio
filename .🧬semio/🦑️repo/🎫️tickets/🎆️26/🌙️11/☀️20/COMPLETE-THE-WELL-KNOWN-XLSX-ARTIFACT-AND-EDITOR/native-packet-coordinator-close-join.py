from pathlib import Path
import hashlib
import json

root = Path(__file__).parent / "🗑️generated"
stage = root / "ingress-payload-close"
leaf = root / "packet-close-quote"
data = (stage / "coordinator-close.rs").read_bytes()
text = data.decode()
begin = text.index("    /// 📏️ Quotes the next coordinator retirement")
end = text.index("    /// 🧹 Retires children and the original extent", begin)
method = text[begin:end]
text = text[:begin] + text[end:]
assert method.count("size_of::<Option<PacketCoverage<S>>>()") == 1
assert method.count("size_of::<Option<HeldCell<S>>>()") == 1
method = method.replace("PacketCoverage<S>", "PacketCoverage<semio_framework_pack_json::ClipboardOctetReader>")
method = method.replace("HeldCell<S>", "HeldCell<semio_framework_pack_json::ClipboardOctetReader>")
method = method.replace("IssuedValueSpan<S>", "IssuedValueSpan<semio_framework_pack_json::ClipboardOctetReader>")
old = "        if self.stage.is_some() || self.consumer.is_some() { return Ok(None); }"
assert method.count(old) == 1
method = method.replace(old, """        if let Some(stage) = self.stage.as_ref() { return stage.numeric_close_quote_exact(); }
        if let Some(consumer) = self.consumer.as_ref() { return consumer.numeric_close_quote_exact(); }""")
needle = "impl PacketCoordinator<semio_framework_pack_json::ClipboardOctetReader>{\n"
assert text.count(needle) == 1
candidate = text.replace(needle, needle + method).encode()
(stage / "coordinator-close-complete.rs").write_bytes(candidate)
digest = lambda data: hashlib.sha256(data).hexdigest()
prepared = json.loads((stage / "coordinator.json").read_text())
original = next(row["preimage"] for row in prepared if row["file"] == "coordinator-close.rs")
manifest = {"path": "📋️packet/coordinator.rs", "preimage": original, "candidate": digest(candidate),
            "intermediate": digest(data), "leaves": {}}
for row in json.loads((leaf / "manifest.json").read_text()):
    filename = row["name"]
    assert row["candidate_sha256"] == digest((leaf / filename).read_bytes())
    manifest["leaves"][filename] = row["candidate_sha256"]
(stage / "coordinator-close-complete.json").write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n")
print(manifest)
