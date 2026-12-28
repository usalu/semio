# Native glTF presence field

The typed `PresentGltfJson` receiver maps a real `GltfJson` child to `Some`, including `GltfJson::Null`; its pure missing-field default is `None`. The existing `NativeMappedReceiver` retains incremental child ownership and avoids an intermediate `FromValue` conversion. The language-neutral `presence.json` corpus tests absent, null, and boolean fields against serde_json object lookup.

The current record derive couples its receiving slot to the actual field type and writes through its offset. Replacing a field slot with this differently typed wrapper would be unsafe. Existing public `Option<GltfJson>` fields therefore remain unchanged; applying this adapter requires a separately typed output receiver boundary or a typed shadow-record mapping. Ordered attribute object fields require a further typed incremental object-to-vector receiver; an ordered persistent map followed by an unbounded conversion is not an acceptable replacement.

The standalone corpus tests the mapping and default policies; it does not yet exercise a full native record. Compilation and native execution were deferred while the release run was waiting for memory.

The three fixture cases passed an independent Python JSON object lookup check through `repo tools exec --light python`.

## Native authored default paths

The derive now permits an authored default path for scalar primitives or primitive arrays of at most 16 elements. It emits a typed inline constant calling the authored const function: the compiler must evaluate it, ruling out runtime allocations and effects. The normal synchronous codec still calls the same function; the seven glTF default functions are now const-compatible. The generated receiver selects the record machine's existing pure-default stage, which quotes the pending owner bytes and work before writing, places the actual typed field, and retires it on cancellation. Unsupported types are rejected by the derive.

The language-neutral expansion corpus covers accepted and rejected types. The receiver corpus covers absent, explicitly default-valued, and overridden scalar and array fields, with serde as an independent oracle and cancelled prefixes. Tree-sitter parsed all four changed Rust sources. Compilation and native execution were not run while build capacity was unavailable.

## Tagged enum original-record subset

Derived enums already expose a union NativeRecordFields schema. The former enum receiver did not support record subsets, so a flattened projection would fail its original subset seed. Tagged enum subsets now retain that same parent source for discriminator selection and create only the selected typed carrier with a subset slot; direct payloads continue to use full slots. Unsupported non-tagged enum subsets are refused. Subset seed and child selection charge their own bool/write and work, and the original closure protocol is unchanged.

The language-neutral subset fixture presents both projection alternatives, with an intentionally invalid unused payload and parent metadata. The paid receiver regression checks each selected value and cancellation prefixes against serde_json. Rust syntax parsing passed; native compilation and execution remain pending machine capacity.

The subsequent type audit found that transparent fields and unnamed enum variant fields could silently ignore an authored `native_receive_with` factory. Both now reject that unsupported placement, with expansion regression cases. Syntax parsing passed; there was no compiler execution.

## Scene graph and ordered attributes

Asset, scene, node, primitive, mesh and morph-target owners now have typed native receiving. The tree engine projects each object member through a checked O(1) type-owned conversion before appending to the funded final Vec. glTF attributes accept exact unsigned accessor indices, retain insertion order and repeated keys, and move the resulting Vec into the primitive or morph target without a second traversal. Invalid entries leave their key and pending value in receiver custody for funded closure. Validation quotes and consumes an additional Work unit. Other tree owners use identity projection; the full checkout search found DslValue, GltfJson and graph PropertyValue.

Language-neutral scene/node and ordered attribute fixtures cover serde comparison, explicit null, repeated keys, invalid member values, morph targets and cancellation prefixes. The fixture JSON and changed Rust syntax parsed. Rust compilation and execution remain pending capacity.

The ordered-attribute corpus passed an independent Python `object_pairs_hook` check, including repeated member names and invalid values. Validation and append run as separate one-Work phases; the refusal phase records its own failure-header receipt before returning, while retaining the original key and child.
