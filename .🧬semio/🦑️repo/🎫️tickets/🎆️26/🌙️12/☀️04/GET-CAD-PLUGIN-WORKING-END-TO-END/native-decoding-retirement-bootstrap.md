# Native Decoding Retirement Bootstrap

The managed native readiness run 20261217T064612947Z-11853-jlz9xk failed on 2026-12-17 at 07:11:59 UTC. The previous log at `.cache/f/ready/native.previous.log` reports E0433, too many leading super keywords, at decode/retirement/🦀️.rs:2, followed by unresolved crate imports.

The live retirement crate manifest still declares `[lib] path = "../../🦀️.rs"`. That file still begins with `use super::{NativeDecodeControl,NativeDecodeProgress,allocation};` and imports decoder-root items through `crate`. The live decode module also includes this file as `mod retirement_loan` and exposes its types. The standalone retirement crate depends on the native decoding crate, while the implementation accesses decoder module siblings and private control internals. Thus it cannot be fixed by changing the first import in isolation; its crate ownership and boundaries must be resolved without introducing a cycle or duplicated types. No Rust files were changed.

No managed build or large test was started because the CAD build is active. After resolving the crate boundary and when the active gate is finished, validate with the managed readiness command used by the parent task; the recorded log does not establish that the current checkout passes.

## Ownership correction

The bootstrap reaches the duplicate crate through the `semio-framework-job-context-step` dependency. Its mounted context implementation used the retirement type once, while the decoder already reexports that same type. The job receiving test also imported the duplicate crate. Both now use the decoder-owned type; the job dependency and duplicate standalone Cargo manifest were removed. The decoder's module and existing continuation tests remain in place. The root and framework lockfiles no longer list the obsolete dependency or package. A scan of Rust sources and Cargo manifests under framework modules found no remaining references. Other lockfiles and the build-owner registry are being handled separately by the parent task.

This was verified by source and lockfile inspection only. No compiler or test ran while the CAD build is active.

## Restored duplicate on later CAD cut

The later live tree had restored the retirement Cargo manifest and job-context-step dependency. The job source still used the decoder-owned type, and the decoder still reexported it. The duplicate manifest, direct job dependency, matching build-owner object, and obsolete package and dependency entries in root, framework and layout bridge lockfiles were removed again. The framework workspace manifest did not contain a matching member. Source scans found no remaining references outside a generated catalog input receipt, which records the old path and needs regeneration by its owner. The duplicate manifest remained absent on a subsequent check.

The cause of restoration is not established. The replica status showed active event churn but does not attribute the file. A broad parallel scan exceeded the local Node REPL memory limit; a sequential scan of the remaining workspace roots found no references. No Cargo build ran.

## Repeated restoration and ownership invariant

The later recreation contained exactly 1,914 JavaScript UTF-16 code units and 2,114 UTF-8 bytes; the apparent size difference corresponds to encoding rather than evidence of changed contents. Live framework Rust and manifest search again found only the duplicate manifest and the job dependency; the job source already used the decoder-owned type. Both duplicate files/lines were removed. The root and framework workspace manifests, root/framework/hub/layout lockfiles and build-owner registry had no obsolete entries on reread.

The new neutral ownership fixture checks the absence of the duplicate package and registrations, the decoder module and reexport, and both job consumers. Its Bun/SQLite test passed one test and 19 assertions. This is a regression detector, not a filesystem lock or a guarantee against a peer or replica re-creating files. The source of repeated recreation remains under separate investigation. No heavy build was started.

## Generic pre-graph diagnostic

The Cargo manifest gate now checks existing closure crate manifests for explicit library paths, parses those manifests with the existing TOML parser, and reads at most 16 KiB from each local regular source. It recognizes only an unconditional first use super:: item after whitespace and line comments; inner/item attributes and block comments are conservatively left to Rust. The source prefix is checked before accepting a cached manifest stamp, so source-only edits cannot bypass it. Existing bilingual refusal, settle retry and cancellation flow is reused. This adds bounded source reads for explicit library roots but no additional tree traversal.

The neutral boundary fixture and SQLite oracle passed two tests and ten assertions, including cfg and nested false-positive cases, source-only changes after a cached stamp and transient correction during settle. Three existing gate cache/retry/cancellation tests passed 18 assertions. This is a conservative early detector and does not prevent peers from recreating files; the full Rust build was not run.
