# IDML Executable Identity

The active immutable cut failed with E0599 because the IDML declaration used the removed ArtifactExecutable::from_function_pointer. The current stdio contract exposes ArtifactExecutable::named, which derives the deterministic executable identity from the capability ID; glTF uses the same interface for mutations. IDML mutation execution remains owned by IdmlMutation and its codec; the removed local pointer wrappers were no longer used.

The live declaration now registers the two schema-owned IDs with named. A Rust unit test was added for building the definition and runtime declaration. A language-neutral fixture, JSON schema, and SQLite oracle check the exact registered IDs and reject the removed API; it failed before the change and passed afterward (1 test, 4 assertions). The Rust test was not run because no second heavy build was authorized while the immutable build continues.

Touched paths:

- ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/🧾️artifact-declaration/🦀️.rs
- ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/🧾️artifact-declaration/🧪️tests/🔣️.json
- ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/🧾️artifact-declaration/🧪️tests/🧬️.json
- ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/🧾️artifact-declaration/🧪️tests/🟦️.test.ts

The current retained source cut and running build remain unchanged; a future cut must include this repair.

## Runtime dispatch trace

The current ArtifactExecutableIdentity is an FNV-derived capability identity, not a function pointer. IDML declaration registers document_codec_bare_with_owners for IdmlSnapshot, IdmlMutation and IdmlCodecOwners. The IDML issuer binds shared semantic publication and replay to PagedOneItemPreparationFactory and MutationApplyEdit. The mutation owner maps both semantic payload kinds to the two enum variants and implements ColdMutation; the IDML I/O owner encodes and decodes both event variants.

Existing retained mutation tests drive the genuine generic issuer through decision, preflight, commit and inverse for a neutral corpus containing admitted replacePart and replacePackage cases. Existing issuer tests assert that one-item and replay preparation owners are present. These are source/test traces: the Rust tests were not run during the active heavy build. The removed pointer wrappers had no call sites apart from the obsolete identity constructor.
