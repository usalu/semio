#!/usr/bin/env python3
"""Step 4: layer rows and path segments shared through `semio-framework-value-shared`. Run after `apply.py`, `apply-depth.py` and `apply-index.py`.
`check` verifies every anchor on the text `apply.py` produces and lists the sites only a compiler can settle; `apply` writes."""
import os, re, runpy, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = HERE.split("/.🧬semio/")[0]
DRAW = f"{ROOT}/✏️s/🔌️plugins/🖍️draw"
ART = f"{DRAW}/🗿️artifacts/🖍️drawing"
ANY = f"{ART}/🏅️standards/🔖️1/🪆️subsets/✳️any"
SCHEMA = f"{ANY}/🧬️schema"
APPLY = f"{SCHEMA}/🔺️diff/🩹️apply-delta/🦀️.rs"
TREE = f"{SCHEMA}/🌳️layer-tree/🦀️.rs"
SNAPSHOT = f"{SCHEMA}/📸️snapshot/🦀️.rs"
MODEL = f"{SCHEMA}/🦀️.rs"
MODEL_CARGO = f"{SCHEMA}/📦️packages/🦀️rust/Cargo.toml"
FRAMEWORK = f"{ROOT}/🧰️framework/🔨️modules"
BINDING = f"{FRAMEWORK}/🗣️dsl/🧬️schema/🪆️binding/🦀️.rs"
BORROWED = f"{FRAMEWORK}/🗣️dsl/🧬️schema/🫳️borrowed/🏭️authored/🦀️.rs"
DSL_CARGO = f"{FRAMEWORK}/🗣️dsl/🧬️schema/📦️packages/🦀️rust/Cargo.toml"
TREE_JSON = f"{FRAMEWORK}/🎒️pack/🔤️json/🛫️encode/🧭️tree/🦀️.rs"
JSON_CARGO = f"{FRAMEWORK}/🎒️pack/🔤️json/📦️packages/🦀️rust/Cargo.toml"
WORKSPACE = f"{ROOT}/Cargo.toml"

mode = sys.argv[1] if len(sys.argv) > 1 else "check"
files, missing = {}, []

if mode == "check":
    held = sys.argv
    sys.argv = [f"{HERE}/apply-index.py", "check"]
    before = runpy.run_path(f"{HERE}/apply-index.py", run_name="prepared")
    sys.argv = held
    files.update(before["files"])

def text(path):
    if path not in files:
        files[path] = open(path, encoding="utf-8").read()
    return files[path]

def replace(path, old, new, count=1):
    source = text(path)
    if new in source:
        return
    if source.count(old) != count:
        missing.append(f"{path}: {source.count(old)} matches, expected {count}, of {old[:110]!r}")
        return
    files[path] = source.replace(old, new)

def function(path, signature, body):
    """Replaces the whole top-level function that starts with `signature`."""
    source = text(path)
    if body in source:
        return
    if source.count(signature) != 1:
        missing.append(f"{path}: {source.count(signature)} functions {signature!r}")
        return
    start = source.index(signature)
    end = source.index("\n}\n", start) + 3
    files[path] = source[:start] + body + source[end:]

def append(path, block):
    if block not in text(path):
        files[path] = text(path).rstrip("\n") + "\n\n" + block

LIST = "semio_s_artifact_draw_drawing_model::SharedList<DrawingLayerNode>"
ANY_LIST = re.compile(r"(?:semio_framework_value_persistent::list::)?PagedList<\s*((?:\w+::)*DrawingLayerNode)\s*,\s*\{\s*usize::MAX\s*\}\s*>")

def retype():
    """Every layer list becomes a shared list; readers keep reading `&DrawingLayerNode`."""
    changed = []
    for folder, _, names in os.walk(ART):
        for name in names:
            path = f"{folder}/{name}"
            if not name.endswith(".rs"):
                continue
            source = text(path)
            new = ANY_LIST.sub(lambda found: f"semio_s_artifact_draw_drawing_model::SharedList<{found.group(1)}>", source)
            if new != source:
                files[path] = new
                changed.append(path)
            elif files[path] == open(path, encoding="utf-8").read():
                del files[path]
    return changed

def model():
    replace(SCHEMA + "/🦀️.rs", "pub const DRAWING_DOCUMENT_SCHEMA: &str", "extern crate self as semio_s_artifact_draw_drawing_model;\npub use semio_framework_value_shared::{Shared, SharedList};\n\npub const DRAWING_DOCUMENT_SCHEMA: &str")
    replace(MODEL, "    pub segments: semio_framework_value_persistent::list::PagedList<PathSegment, {usize::MAX}>,\n",
            "    pub segments: semio_framework_value_shared::Shared<semio_framework_value_persistent::list::PagedList<PathSegment, {usize::MAX}>>,\n")
    replace(MODEL_CARGO, "[dependencies]\n", "[dependencies]\nsemio-framework-value-shared = { workspace = true }\n")
    replace(MODEL_CARGO, 'testkit = ["dep:serde"', 'testkit = ["dep:serde", "semio-framework-value-shared/serde"')
    replace(APPLY, "        path.segments = segments.clone();\n", "        path.segments = segments.clone().into();\n")

def walkers():
    function(TREE, "pub fn update_layer_in_tree(", f"""pub fn update_layer_in_tree(layers: &mut {LIST}, target_id: &(impl semio_framework_value::paged::Utf8Text + ?Sized), mutator: &mut impl FnMut(&mut DrawingLayerNode)) -> bool {{
    let Some(at) = layers.iter().position(|layer| holds_layer(layer, target_id)) else {{ return false }};
    let Some(layer) = layers.get_mut(at) else {{ return false }};
    if layer_id(layer).eq_text(target_id) {{
        mutator(layer);
        return true;
    }}
    matches!(layer, DrawingLayerNode::Group(group) if update_layer_in_tree(&mut group.children, target_id, mutator))
}}

/// 🔎️ Whether `layer` is `target_id` or holds it, read without copying anything.
pub fn holds_layer(layer: &DrawingLayerNode, target_id: &(impl semio_framework_value::paged::Utf8Text + ?Sized)) -> bool {{
    layer_id(layer).eq_text(target_id) || matches!(layer, DrawingLayerNode::Group(group) if group.children.iter().any(|child| holds_layer(child, target_id)))
}}
""")
    function(TREE, "pub fn remove_layer_from_tree(", f"""pub fn remove_layer_from_tree(layers: &mut {LIST}, target_id: &(impl semio_framework_value::paged::Utf8Text + ?Sized)) -> bool {{
    if let Some(index) = layers.iter().position(|layer| layer_id(layer).eq_text(target_id)) {{
        layers.remove_row(index);
        return true;
    }}
    let Some(at) = layers.iter().position(|layer| holds_layer(layer, target_id)) else {{ return false }};
    matches!(layers.get_mut(at), Some(DrawingLayerNode::Group(group)) if remove_layer_from_tree(&mut group.children, target_id))
}}
""")
    function(TREE, "pub fn extract_layer_node(", f"""pub fn extract_layer_node(layers: &mut {LIST}, target_id: &(impl semio_framework_value::paged::Utf8Text + ?Sized)) -> Option<DrawingLayerNode> {{
    if let Some(index) = layers.iter().position(|layer| layer_id(layer).eq_text(target_id)) {{
        return Some(layers.remove(index));
    }}
    let at = layers.iter().position(|layer| holds_layer(layer, target_id))?;
    let DrawingLayerNode::Group(group) = layers.get_mut(at)? else {{ return None }};
    extract_layer_node(&mut group.children, target_id)
}}
""")
    function(TREE, "fn insert_layer_in_parent(", f"""fn insert_layer_in_parent(layers: &mut {LIST}, parent_id: &str, index: usize, node: DrawingLayerNode) -> bool {{
    let Some(at) = layers.iter().position(|layer| matches!(layer, DrawingLayerNode::Group(_)) && holds_layer(layer, parent_id)) else {{ return false }};
    let Some(DrawingLayerNode::Group(group)) = layers.get_mut(at) else {{ return false }};
    if group.base.id == parent_id {{
        let at = index.min(group.children.len());
        group.children.insert(at, node);
        return true;
    }}
    insert_layer_in_parent(&mut group.children, parent_id, index, node)
}}
""")
    replace(TREE, "for child in &mut group.children{identify(child,identities,ids)?;}", "for at in 0..group.children.len(){if let Some(child)=group.children.get_mut(at){identify(child,identities,ids)?;}}")
    replace(TREE, "DrawingLayerNode::Group(group)=>{for child in &mut group.children{references(child,ids);}}", "DrawingLayerNode::Group(group)=>{for at in 0..group.children.len(){if let Some(child)=group.children.get_mut(at){references(child,ids);}}}")

def journal():
    """Rows move through the delta as handles, so a moved or surviving sibling is never copied."""
    row = "semio_s_artifact_draw_drawing_model::Shared<DrawingLayerNode>"
    replace(APPLY, "type Row = DrawingLayerNode;\nfn node_of(row: &Row) -> &DrawingLayerNode {\n    row\n}\nfn fresh_row(layer: &DrawingLayerNode) -> Row {\n    layer.clone()\n}\nfn pop_one(list: &mut Layers) -> Option<Row> {\n    list.pop()\n}\nfn push_one(list: &mut Layers, row: Row) {\n    list.push(row);\n}\n",
            f"type Row = {row};\nfn node_of(row: &Row) -> &DrawingLayerNode {{\n    row\n}}\nfn fresh_row(layer: &DrawingLayerNode) -> Row {{\n    Row::new(layer.clone())\n}}\nfn pop_one(list: &mut Layers) -> Option<Row> {{\n    list.pop_row()\n}}\nfn push_one(list: &mut Layers, row: Row) {{\n    list.push_row(row);\n}}\n")

def retire():
    replace(SNAPSHOT, "        match level.pop() {\n", "        match level.pop_row().map(|row| row.into_inner()) {\n")
    replace(SNAPSHOT, "            Some(DrawingLayerNode::Group(mut group)) => {\n", "            Some(Some(DrawingLayerNode::Group(mut group))) => {\n")
    replace(SNAPSHOT, "            Some(node) => node.retire_decoded(),\n", "            Some(Some(node)) => node.retire_decoded(),\n            Some(None) => {}\n")
    replace(SNAPSHOT, "    let mut forest = vec![layers];\n", "    let mut forest = vec![layers];\n", 1)

def framework():
    files[f"{FRAMEWORK}/🌱️value/🤝️shared/📦️packages/🦀️rust/Cargo.toml"] = open(f"{HERE}/shared-crate.toml", encoding="utf-8").read()
    replace(WORKSPACE, "members = [\n", 'members = [\n    "🧰️framework/🔨️modules/🌱️value/🤝️shared/📦️packages/🦀️rust",\n')
    append(WORKSPACE, '[workspace.dependencies.semio-framework-value-shared]\npath = "🧰️framework/🔨️modules/🌱️value/🤝️shared/📦️packages/🦀️rust"\n')
    for cargo, relative in ((DSL_CARGO, "../../../../🌱️value"), (JSON_CARGO, "../../../../🌱️value")):
        replace(cargo, "[dependencies]\n", f'[dependencies]\nsemio-framework-value-shared = {{ path = "{relative}/🤝️shared/📦️packages/🦀️rust" }}\n')
    append(BINDING, """/// 🤝️ A shared value has the schema, value and decoding of the value it shares.
impl<T: DslField + semio_framework_value::retirement::RetireOwned + Send + Sync> DslField for semio_framework_value_shared::Shared<T> {
    fn projection_identity(&self) -> usize { DslField::projection_identity(self.as_ref()) }
    fn projection_view(&self, path: &[usize]) -> Result<native_encoding::FieldProjectionView<'_>, ValueError> { DslField::projection_view(self.as_ref(), path) }
    fn projection_key(&self, path: &[usize], index: usize) -> Result<&str, ValueError> { DslField::projection_key(self.as_ref(), path, index) }
    fn to_value_controlled(&self, control: &mut NativeEncodeControl<'_>) -> Result<FieldValue, ValueError> { T::to_value_controlled(self.as_ref(), control) }
    fn to_record_controlled(&self, control: &mut NativeEncodeControl<'_>) -> Result<RecordValue, ValueError> { T::to_record_controlled(self.as_ref(), control) }
    fn retire_decoded(self) { if let Some(value) = self.into_inner() { T::retire_decoded(value); } }
    fn shape() -> Shape { T::shape() }
    fn shape_controlled<C: NativeSchemaControl>(control: &mut C) -> Result<Shape, ValueError> { T::shape_controlled(control) }
    fn to_value(&self) -> FieldValue { T::to_value(self.as_ref()) }
    fn from_value(value: &FieldValue) -> Result<Self, String> { T::from_value(value).map(Self::new) }
    fn from_value_controlled(value: &FieldValue, control: &mut NativeDecodeControl<'_>) -> Result<Self, ValueError> {
        control.charge(size_of::<T>())?;
        control.scoped_stage(|control| T::from_value_controlled(value, control)).map(Self::new)
    }
    fn from_record_controlled(record: &RecordValue, control: &mut NativeDecodeControl<'_>) -> Result<Self, ValueError> {
        control.charge(size_of::<T>())?;
        control.scoped_stage(|control| T::from_record_controlled(record, control)).map(Self::new)
    }
}

/// 📚️ A shared list is the paged list of its rows on every DSL surface.
impl<T: DslField + semio_framework_value::retained_clone::RetainedClone + Send + Sync> DslField for semio_framework_value_shared::SharedList<T> {
    fn shape() -> Shape { Shape::List(Box::new(T::shape())) }
    fn shape_controlled<C: NativeSchemaControl>(control: &mut C) -> Result<Shape, ValueError> { control.scoped_depth(64, |control| Ok(Shape::List(producer::boxed(T::shape_controlled(control)?, control)?))) }
    fn to_value(&self) -> FieldValue { DslField::to_value(self.rows()) }
    fn to_value_controlled(&self, control: &mut NativeEncodeControl<'_>) -> Result<FieldValue, ValueError> { DslField::to_value_controlled(self.rows(), control) }
    fn from_value(value: &FieldValue) -> Result<Self, String> { DslField::from_value(value).map(Self::from_rows) }
    fn from_value_controlled(value: &FieldValue, control: &mut NativeDecodeControl<'_>) -> Result<Self, ValueError> { DslField::from_value_controlled(value, control).map(Self::from_rows) }
    fn projection_view(&self, path: &[usize]) -> Result<native_encoding::FieldProjectionView<'_>, ValueError> { DslField::projection_view(self.rows(), path) }
    fn projection_key(&self, path: &[usize], index: usize) -> Result<&str, ValueError> { DslField::projection_key(self.rows(), path, index) }
    fn retire_decoded(self) { for value in self { T::retire_decoded(value); } }
}
""")
    append(BORROWED, """impl<T: BorrowedDslField> BorrowedDslField for semio_framework_value_shared::Shared<T> { const SHAPE: BorrowedShape = T::SHAPE; }
impl<T: BorrowedDslField + semio_framework_value::retained_clone::RetainedClone + Send + Sync> BorrowedDslField for semio_framework_value_shared::SharedList<T> { const SHAPE: BorrowedShape = BorrowedShape::List(borrowed_field_shape::<T>); }
""")
    append(TREE_JSON, """impl<T: ArtifactCanonicalJsonTree> ArtifactCanonicalJsonTree for semio_framework_value_shared::Shared<T> {
 fn canonical_tree_octets(&self)->Option<&[u8]>{self.as_ref().canonical_tree_octets()}
 fn canonical_tree_octet_source(&self)->Option<&dyn semio_framework_value::ByteReadSource>{self.as_ref().canonical_tree_octet_source()}
 fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{self.as_ref().canonical_tree_node()}
 fn canonical_tree_child(&self,ordinal:usize)->Result<&dyn ArtifactCanonicalJsonTree,ValueError>{self.as_ref().canonical_tree_child(ordinal)}
 fn canonical_tree_key(&self,ordinal:usize)->Result<ArtifactCanonicalJsonText<'_>,ValueError>{self.as_ref().canonical_tree_key(ordinal)}
}
impl<T: ArtifactCanonicalJsonTree + semio_framework_value::retained_clone::RetainedClone + Send + Sync> ArtifactCanonicalJsonTree for semio_framework_value_shared::SharedList<T> {
 fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::Array(self.len()))}
 fn canonical_tree_child(&self,ordinal:usize)->Result<&dyn ArtifactCanonicalJsonTree,ValueError>{self.get(ordinal).map(|value|value as &dyn ArtifactCanonicalJsonTree).ok_or_else(||refusal("canonical original shared ordinal is absent"))}
}
""")

changed = retype()
model()
walkers()
journal()
retire()
framework()

open_sites = []
SITE = re.compile(r"\.iter_mut\(\)|&mut [\w.]*\b(layers|children)\b\s*\{|PagedList::(new|default)\(\)|DrawingPathBody\s*\{(?!\s*\.\.)|\.segments\.(push|insert|remove|clear|get_mut)\(|\.segments\s*=[^=]")
for folder, _, names in os.walk(ART):
    for name in names:
        path = f"{folder}/{name}"
        if name != "🦀️.rs" or "🧪️" in path:
            continue
        source = files.get(path) or open(path, encoding="utf-8").read()
        for number, line in enumerate(source.split("\n"), 1):
            if SITE.search(line):
                open_sites.append(f"{os.path.relpath(path, ART)}:{number}")

if missing:
    print("\n".join(missing))
    sys.exit(1)
if mode == "apply":
    for path, source in files.items():
        os.makedirs(os.path.dirname(path), exist_ok=True)
        open(path, "w", encoding="utf-8").write(source)
    print(f"apply: wrote {len(files)} files")
else:
    print(f"check: every anchor matches; {len(changed)} files retyped, {len(files)} files would change")
    print(f"{len(open_sites)} sites for the compiler to settle:")
    print("\n".join(open_sites))
