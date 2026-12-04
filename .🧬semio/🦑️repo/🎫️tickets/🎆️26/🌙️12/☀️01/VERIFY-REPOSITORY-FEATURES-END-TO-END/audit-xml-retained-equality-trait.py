"""🧪 Audit XML equality derives against the existing typed recursive owner contract."""
from pathlib import Path
import tomllib
root=Path.cwd()
xml=root/"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema/📸️snapshot"
source=(xml/"🦀️.rs").read_text()
for kind,name in [("struct","XmlAttr"),("enum","XmlNode")]:
    start=source.index("pub "+kind+" "+name)
    head=source[source.rfind("#[derive(",0,start):start]
    assert "semio_framework_value::RetainedEquality" in head
    assert 'equality = "::semio_framework_value_equality"' in head
assert 'pub use semio_framework_value_equality::retained_equality;' in source
node=source[source.index('pub enum XmlNode'):source.index('/// 📰 Well-formed XML document root.')]
for field in ['name: String','attrs: Vec<XmlAttr>','children: Vec<XmlNode>','Text { text: String }','CData { text: String }','Comment { text: String }','ProcessingInstruction { target: String, data: String }']:
    assert field in node, field
value=root/'🧰️framework/🔨️modules/🌱️value'
derive=(value/'✨️derive/🟰️equality/🦀️.rs').read_text()
assert 'let ty=&field.ty' in derive and 'type Equality=#eq::RetainedRecordEquality<Self>' in derive
assert 'const INLINE_PAIR_BYTES:Option<usize>=None' in derive and 'fn inline_equal(_:&Self,_:&Self)->Option<bool>{None}' in derive
assert 'invocation.identity()!=key.0' in derive and 'effect.work_source_turn()' in derive
sequence=(value/'📋️list/🟰️equal/⚙️sequence/🦀️.rs').read_text()
assert 'unsafe impl<T:RetainedEquality> RetainedEquality for Vec<T>' in sequence
assert 'ManuallyDrop<Option<Box<T::Equality>>>' in sequence
existing=(value/'🌳️tree/🟰️equal/🧪️tests/🦀️.rs').read_text()
assert 'enum Node{' in existing and 'Sequence(Vec<Node>)' in existing and 'EqualityDerive' in existing
assert 'retained_typed_equality_matches_portable_original_fields' in existing and 'retained_typed_equality_cancellation_keeps_original_leases' in existing
manifest=tomllib.loads((xml/'📃️document/📦️packages/🦀️rust/Cargo.toml').read_text());name='semio-framework-value-equality';assert name in manifest['dependencies']
for lock in ['✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/Cargo.lock','✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.lock']:
    doc=tomllib.loads((root/lock).read_text());package=next(p for p in doc['package'] if p['name']=='semio-s-artifact-stdio-xml-snapshot-document');assert name in package['dependencies']
print("XML node/attribute derives select the existing recursive retained owner; dependency edges are present (static audit)")
