# Retained clone seed identities

The held CAD renderer build emitted four E0061 errors from scalar, string and both tuple macro expansions. The retained compiler records are in `.cache/b/r/m/u/l/pb0964d/wasm32-unknown-unknown/prototype/build/semio-framework-value-retained-clone/2375c0aa060b08be/fingerprint/output-lib-semio_framework_value_retained_clone`. The current NativeSeedTemplate::fields requires an explicit stable seed-plan identity; the three engine implementations still supplied the previous three arguments.

Scalar and string now identify their fixed, distinct initialization plans as `semio.value.retained-clone.scalar/v1` and `semio.value.retained-clone.string/v1`. The tuple macro derives the tuple-2 and tuple-3 identities from the declared cursor type using compile-time stringify and a versioned prefix; generic parameters remain part of the statically typed backing, while the plan identity distinguishes these structurally different plans. The existing tuple native seed unit test now asserts all four identities and retains its bounded part checks.

The language-neutral seed-identities.json and independent SQLite uniqueness check were red in `20261209T180221121Z-66268-4qxdo1` and green in `20261209T180252276Z-66759-j7o8ia` (1 test / 7 assertions). The updated native Rust test has not yet been compiled or run. Other production consumers in owned decode, projection and ordered-map still use the old signature; this scoped change does not claim the entire workspace is fixed.

The ordered-map clone cursor also required the new identity; it now uses `semio.value.retained-clone.ordered-map/v1`. The expanded neutral fixture and SQLite oracle were red in `20261209T180332925Z-67667-c4vuyh` and green in `20261209T180425358Z-68702-wswm13` (1 test / 8 assertions). A concurrent replica overwrote the first macro edits; after coordination, the same four distinct deterministic identities and native assertions were reapplied, preserving the other owner’s unrelated work.

The attempted exact `repo test-rust --no-merge` unit `20261209T180447574Z-69316-w7xehs` refused before Cargo because the root workspace does not enumerate this crate. It did not run native tests. The genuine CAD held-cut rerun is the next compiler check.

A concurrent writer subsequently changed the ordered-map ID to `retained-clone.ordered-map`; it remains a distinct valid plan identity, so the fixture follows that live value. Recheck `20261209T180522780Z-70228-zdx6hm` passed 1 test / 8 assertions.
