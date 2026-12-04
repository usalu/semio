# Retained Mutation Source Boundary

The initial twelve direct Rust sources total 291,342 bytes, excluding nested test sources, so the reported 264,696 bytes is an early stop rather than the whole closure. A coherent runtime carve is the retained diff owner and its ordered sequence (44,593 and 39,599 bytes), depending on the common retained field owner and a shared binding-demand primitive. The existing mutation-diff crate is the lower algebra owner; moving retained orchestration into it would reverse its intended dependency direction.

The initially inspected retained diff tests predated the runtime API: their implementation supplied preflight, commit with a clone grant, and close_step, while the actual RetainedDiffApply contract requires preflight_reply, commit with a retained allocation effect, and close_reply. The mutation unit laws also imported its Projection and Diff fixtures, while the diff tests inspected the private owner apply field. A correct carve needs fixture ownership and real grant/reply law updates together, plus workspace and lock integration and actual managed Rust tests. Moving those files or suppressing tests would hide this mismatch rather than preserve coverage.

At the end of the initial audit no source had changed. The in-progress extraction below is now staged; no Cargo has been run by this work.

## In-progress extraction

The retained diff and ordered sequence now have a separate internal package, with their common binding quote in retained-field and the parent re-exporting the owner. The first 13 parent/test source files total 237,960 bytes, below the 262,144-byte boundary. A neutral source roster and Bun TOML oracle pass 32 assertions over package ownership, both current locks, resolved dependencies and the source sizes.

The central diff test fixture and drivers have been rewritten toward the current original reply and effect interfaces; another agent owns mutation tests and a separate agent owns native receiving tests. This work remains uncompiled and the native receiving migration is not complete. Rustfmt is absent from the installed toolchain. No Cargo was run.

The receiving law migration exposed a genuine production gap: pending native field actions report original-control requirements, but the currently exposed close path cannot recover those pending actions. Its owner is implementing the original-authority recovery before the law can be migrated without loss. The parent mutation laws have been migrated separately but are also awaiting Rust compilation.

The existing web-tree-sitter Rust grammar independently parses the extracted diff, sequence, shared field and both migrated law files without syntax errors. It cannot parse pre-existing associated-type bounds in the retained root, so that root remains subject to real Rust compilation.

A separately named `original-diff-receiving` integration target is registered for the receiving law so its full authority fixture can grow without making the parent unit-test closure exceed the byte boundary. The original nested test remains attached until its standalone migration is complete.

The closure check recursively follows Rust `#[path]` declarations and compares the discovered files with the neutral roster before summing bytes; it is not the managed compiler admission itself.

The four native recovery draft files were added to the independent grammar check and parse without errors; this does not establish type or behavioral correctness.

## Current receiving fixture growth

The Source Bank is now reachable from the still-nested receiving law. The recursively discovered parent unit-test closure has 14 files and measured 266,036 bytes on this check, exceeding the 262,144-byte bound by 3,892; the neutral budget regression fails accordingly, while the independent syntax test passes. The receiving law must be completed as the registered standalone target before its nested declaration can be removed and the roster updated. File count remains below its 32-file cap.

The Source Bank scaffold was subsequently moved out of the registered receiving module. The neutral roster was updated to match the live nested source, and the retained boundary/syntax checks pass again (33 assertions). This does not mean the receiving law has been migrated or compiled.

## Same-source receiving target

The registered `same-source-receiving` entry is now independently checked with `readRustSourceClosureV1` under macOS/aarch64 test cfg, preserving the existing nested/unit and original receiving-target checks. Its actual closure is 3 files / 82,675 bytes against limits of 32 files / 262,144 bytes. The focused Bun test passes 3 tests and 37 assertions; no Cargo or Rust source changes were made for this census.
