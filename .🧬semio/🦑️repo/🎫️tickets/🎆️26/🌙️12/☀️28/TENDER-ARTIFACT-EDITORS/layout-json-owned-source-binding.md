# Paid original-source binding for owned Layout JSON input

The existing generic `semio_plugin::natural_json::NaturalJsonOwner` accepts an already-owned contiguous Vec without a second input copy. It now exposes `original_binding_demand()`, `bind_original_source(&mut StepContext)` and `check_original_source(&StepContext)`. Binding is a separately paid fixed-header move and is only accepted while the owned input remains untouched and within its declared maximum. It captures the actual Job payload/operation/generation binding and original Source issuer. Once bound, source mismatch is rejected before receiving work, output handoff, or original close; the binding itself is retired by a quoted, paid close turn. A caller must check the binding before asking for source-derived work demands.

This binds subsequent operations to the issuer; it does not prove that an arbitrary Vec originated there. The PDF parent must retain provenance by obtaining the Vec from its authenticated `AttachmentCopy::take` under the same Source before binding it, and must settle both owners' receipts. `with_owned_bytes_and_budget` and the existing mounted `admit_owned_natural_host` retain their prior behavior: this is an explicit opt-in rather than a new requirement for ordinary Artifact-context Layout Open. No new parser or PDF action was mounted.

The `layout-paged-projection` harness includes the actual production JSON core, source and owner code and the real Job/receiver types. Its full warm offline/locked suite passed 50/50. New tests cover an insufficient copy grant, exact binding receipt, refusal from a different issuer with the same operation/generation, successful incremental typed String receive under the original issuer, refusal of foreign close, paid original close, and refusing to add a binding after input admission. These tests establish the generic source-bound admission/lifecycle; they do not compile or decode the actual `LayoutSnapshot`, prove PDF attachment provenance end to end, or establish Tender semantic validation. The actual Layout editor is separately over the current source-size gate, so no additional dependency or public Layout editor API was added. `repo limits` reported nothing near or over for the touched framework source files.

From the ticket root:

```sh
NATIVE_TYPES_TARGET="$PWD/🗑️generated/native-types/hub" CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 sh native-types-cargo.sh test -j1 --offline --locked --manifest-path layout-paged-projection/Cargo.toml --lib --quiet
```
