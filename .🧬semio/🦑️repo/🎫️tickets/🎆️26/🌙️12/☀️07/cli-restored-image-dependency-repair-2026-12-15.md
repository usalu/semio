# CLI Restored Image Dependency Repair

The live CLI manifest again listed seven path dependencies whose crates had been removed with disk-image storage. All seven paths were absent and none appeared in the previously compiled cut `5be837d5844c`. Removed those declarations while retaining direct `semio-framework-replica-boundary` and `semio-framework-repo-js-regex`. A subsequent path check found no missing CLI manifest dependency paths. The coordinator owns the root workspace manifest and lockfile.

The live native Cargo session and hooks had also reacquired references to the deleted image-shards crate, image lane growth and an image store gate whose module was absent. Reconciled the two source files with the compiled directory-backed cut, retaining the later observer replacement and `hold_decision` behavior. Directory volume accounting and the existing out-of-space retry and critical guard remain. The restored image-only launch and effective-free tests referenced absent fixtures and were removed with those paths.

A read-only framework-wide Rust scan found no references to the seven removed crate identifiers after reconciliation, and the two session files' `#[path]` modules exist. No native build or parallel installation was started; compilation and runtime behavior of this reconciliation remain to be verified by the coordinator's normal build.
