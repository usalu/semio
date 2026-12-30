from pathlib import Path
import sys
root=Path(sys.argv[1]) if len(sys.argv)>1 else Path(".")
base=root/"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/📸️snapshot/🧳️snapshot-root"
s=(base/"🌐️retained-uri/🦀️.rs").read_text();model=(base/"🦀️.rs").read_text()
assert "use super::GltfSnapshot;" in s and "ValueError, ValueRefusalKind" in s
assert "pub buffers: Vec<Vec<u8>>" in model
assert "source: RetainedCloneRef<'_, GltfSnapshot>" in s and ") -> Result<Option<(Self, RetainedCloneProgress)>, ValueError>" in s
assert 'snapshot.document.buffers.get(index).ok_or_else(|| refusal("glTF buffer metadata is absent"))?' in s
assert 'snapshot.buffers.get(index).ok_or_else(|| refusal("glTF resolved buffer is absent"))?' in s
assert "Ok::<&[u8], ValueError>(bytes.as_slice())" in s, "project closure must return its actual borrowed bytes and ValueError"
print("projection return type matches the borrowed model field and caller error")
