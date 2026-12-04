# Tagged Pack receiver cutover — 2026-12-04

Hub cut e3a09cce8ef1 failed E0599 because OriginalTaggedPackValueReceiving::admit called absent OriginalPackValueReceiving::admit_tagged_key; the actual protocol-framing admission was named admit_tagged. In the same live partial cutover, the tagged-field macro referred to absent admit_field.

The tagged receiver now admits keys through the existing tagged parser and admits field-tagged records through the same parser while retaining the authored discriminator. Before native binding, each funded, checkpointed turn validates one decoded object field, rejecting non-object payloads and an embedded duplicate discriminator. It preserves the protocol tag and the original source/range and reuses the existing native tuple binding, normal receipt, and retirement paths. No persistent wire schema changes.

Existing tests in 📦️pack-value/🧪️tests/🦀️.rs already use the language-neutral tagged fixture and compare cold encoding/decoding, key and field receive, nested coordinates and malformed duplicate discriminator. The previous missing methods made the test compile fail by inspection. A narrow semio-os-dsl compile and these runtime laws are required; root orchestrates all Rust builds. Native binding for internally tagged enum is not yet verified by execution.

## Field-funded receive

Native V2 compiled and field test reached a 12,897-byte copy quote with only 4,096 per turn, producing no-progress WorkLimit. The generic NativeOwnedStorage seed quote is size_of::<T>() plus a bool and its actual seed action is atomic; the field binding passes through this path. This makes it unsafe to cap the quote without actual staged custody. A 32,768-byte quantum is present in the host component preparation/maintenance/close fixture and several real Store replay tests, but no universal production lower bound has been proved; grant sizes remain caller-owned.

The field completion law now uses an explicit 32,768 quantum. A distinct actual turn drives to a required >4,096-byte quote, offers 4,096 and asserts zero progress/work and identical quote/work, then resumes funded and checks decoded output and terminal-empty closure. This preserves underfunded coverage without inventing a smaller physical quote. The root orchestrates the next focused native run; these edits have not yet been executed.

## Superseded casing hypothesis

The hypothesis in this section was disproved by V4; see the correction below.


Protocol record names are kebab-case; the cold decoder maps them to PascalCase for external-key enums and camelCase for field-tagged enums. A concurrent receiver revision had copied the raw protocol name for both. The tagged receiver now quotes and reserves the actual canonical byte length (omitting separators) and uses the existing cold casing function for the selected mode. A neutral set-title fixture covers both SetTitle and setTitle, comparing authored bytes, cold decode and native decode. The focused run is pending; no claim of a passing native test.

## Array nested work quote

V3 passed basic field, key and both denial laws but failed coordinates with UnsupportedOwner: native receiver lacks its nested work quote. Fixed-array NativeArrayReceiver selected a nested child at phase 3 without overriding the protocol default that refuses unquoted nested work. Its new override preserves the local quote or delegates the exact work quote to the existing child using the same projected element Source as actual nested advance. The existing language-neutral array storage law now compares those parent and child quotes at an actual nested frontier and retains its funded closure checks. Source-level fix only; root runs focused native tests.

## Direct native statement spelling correction

V4 exposed a flaw in the prior casing inference: the tuple Source presents variant_tag, and the current native enum selector matches that route against spec.statements, populated by the derive statement_keyword (authored DSL key, normally kebab-case), rather than spec.all, populated by value wire names. The receiver therefore must carry the raw protocol statement name in both tag modes. The cold decoder constructs separate PascalCase/camelCase value representations; that does not apply to the native tuple Source. The receiver was corrected to quote/reserve and carry the exact raw keyword, retaining paid discriminator validation. The multiword set-title witness exercises this representation boundary; V5 remains required.
