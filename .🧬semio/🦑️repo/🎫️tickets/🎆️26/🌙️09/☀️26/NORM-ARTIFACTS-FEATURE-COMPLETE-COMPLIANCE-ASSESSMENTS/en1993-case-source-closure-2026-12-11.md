# EN 1993 case mutation source closure

The general-materials mutation crate mounted four material/section leaves and seven case leaves in one 34-file native source closure. Case leaves now live in a sibling `general-cases` crate, while the original `general-materials` crate reexports the same public modules and retains all existing `GeneralMaterialsMutation` variants. Case insert/remove cross-references remain in the same new crate. The existing shard forwards the test-support feature; the new package is registered in the EN 1993 workspace. No leaf logic, payload, wire tag or fixture changed.

The repository native source-closure reader reports 13 files, 16,240 bytes and 245 active lines for general-materials; general-cases has 22 files, 24,928 bytes and 350 active lines. Both are under the 32-file, 262,144-byte and 4,000-line ceilings. Fourteen independent case mutation and inverse fixture handlers passed. This is not a native Rust compilation: Cargo lock settlement and the queued full build must account for the new package.

## Lock settlement

The hub, fixture-sweep, Norm mutation bridge and EN 1993 Cargo locks now declare the cases package and its materials-owner edge; their package dependency lists reflect the new manifest and each lock’s existing serde feature context. The strict limits check also found an unrelated obsolete checks edge on the EN 1993 aggregate mutation lock record; the aggregate manifest does not declare that dependency, so the stale edge was removed. `repo limits --strict` passed on all three changed manifests and two compile units. Fleet memory peak records were unavailable, so that part was skipped by the tool. No Cargo compile was run.
