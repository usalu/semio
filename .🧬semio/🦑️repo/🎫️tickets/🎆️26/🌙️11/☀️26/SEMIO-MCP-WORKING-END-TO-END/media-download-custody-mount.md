# Original download custody mount

The release compiler reported missing `semio_plugin_decl_media::OriginalDownloadCustody`. The genuine paid owner already exists in `🔌️plugin/📜️declaration/🎞️media/📤️original-download-custody/🦀️.rs`, alongside authored unit and integration tests and declared direct dependencies. Its parent crate had no module declaration or public export. The media crate root now mounts and re-exports this owner. The implementation retains the actual download and same-Source loan, provides paid transfer and `close_step` with `StepContext`, and requires terminal retirement on Drop. No caller or ownership policy was altered.

A lightweight source check verified the module path, export, owner, close/Drop APIs and relevant declared dependencies. This is not a Rust typecheck or an execution of the authored tests; the next admitted native build must validate the newly mounted implementation and downstream caller. The completion-cell owner separately needs a real same-Source retirement turn; `RetainedAllocationEffect` by itself cannot close this owner.

## Narrow typecheck attempt

The release media Cargo fingerprint is retained at `.cache/b/r/m/u/l/q6005e8/release/build/semio-plugin-decl-media/e734aabb28bc839d`, with its dependency fingerprint and SVH sidecar. The recorded Cargo output does not contain the original rustc invocation, and the same output directory has multiple media hashes. The existing ticket metadata checker targets a historical Build44 debug snapshot and assumes a unique output per fingerprint; it cannot safely select this release graph unchanged. No supported exact single-unit invocation was established, so no typecheck was run and no broad Cargo pass was started. The next admitted Cargo run remains the authoritative typecheck.

## Release typecheck follow-up

The actual release typecheck exposed missing owner methods in the newly mounted source. The media owner now provides its declared maximum and a bounded indexed page borrow under the gate, requiring a sealed and undrained queue plus a Source turn and charged work; the queue has a wraparound index regression. The page-reservation owner exposes an exact registry pointer check. The native retirement callback now returns unit because its boolean was unused, retaining the existing complete unit-typed Source outcome and all refusal fields. The real claimed queue integration loop separates returned-claim, wrong-serial and reserved-retirement turns. These changes have not yet been compiled or run. The separate StepContext and native lease/Source APIs remain with their current owner.

The optional probe-job SDK journey was paused after creating its module, fixture and census branch; it has not been tested or exercised live and is not acceptance evidence.
