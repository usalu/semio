from pathlib import Path
import sqlite3

root = Path('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin')
parent = (root / '🗃️document/🗄️document-archive-load/📥️paged-parent.rs').read_text()
loader = (root / '🗃️document/🗄️document-archive-load/🦀️.rs').read_text()
ladder = (root / '🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs').read_text()
assert 'pub require_current_document: bool' in parent
assert 'new(pages: DocumentArchiveParentPages, require_current_document: bool)' in parent
assert 'pages: Some(pages), require_current_document,' in parent
assert 'PagedArchiveParent::new(pages, require_current_document)' in loader
assert 'parent.require_current_document && history.doc_id != current.id' in ladder
assert 'history.schema != A::DOCUMENT_SCHEMA' in ladder
db = sqlite3.connect(':memory:')
for required, matches, schema, accepted in [(0,0,1,1),(0,1,1,1),(1,0,1,0),(1,1,1,1),(0,1,0,0),(1,1,0,0)]:
    actual = db.execute('select ? and (not ? or ?)', (schema, required, matches)).fetchone()[0]
    assert actual == accepted
print('Paged archive integrity source and six SQLite cases passed')
