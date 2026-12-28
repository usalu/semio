from pathlib import Path

root = Path(__file__).resolve().parents[7]
base = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/"
docs = base / '📄️docs/🦀️.rs'
unit = base / '🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs'
old = 'semio_plugin_document_media::ArchiveLoadIntent::Restore'
new = 'semio_plugin_instance_docs::ArchiveLoadIntent::Restore'
doc_text = docs.read_text()
unit_text = unit.read_text()
assert 'pub use semio_plugin_document_media::ArchiveLoadIntent;' not in doc_text
assert unit_text.count(old) == 1 and new not in unit_text
assert docs.read_text() == doc_text and unit.read_text() == unit_text
docs.write_text(doc_text + 'pub use semio_plugin_document_media::ArchiveLoadIntent;\n')
assert unit.read_text() == unit_text
unit.write_text(unit_text.replace(old, new))
