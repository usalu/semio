# Section successor type audit

The 89-row successor manifest SHA-256 is `73238890b0ac9d9734df580925c20d625ffde9a1ff93efc3d0efc6796fe45d05`. This is a read-only source audit, not a Rust type check. No definite compilation error was established in the inspected Section row custody and grid-close paths.

The staged outline `OutlinePages` is `semio_framework::PagedList<Vec<String>, { usize::MAX }>`; the pinned framework facade reexports `semio_framework_value::PagedList`, so the `Pages` alias in `OutlineRowsRetirement` names the same type. `OutlineIndex::into_retirement` returns `Arc<OutlinePages>`, matching `ArcLease<Pages>::new`, and the builder returns the owned pages and optional string cursor used by `OutlineRows`. The relevant retirement implementations require `RetireOwned` for pages and a `Sync` payload. Their visible bounds and the component types are consistent, but derive expansion was not compiled.

The staged `SpatialGrid` holds `Option<Vec<Rect>>`, `Option<Vec<u32>>`, and `BTreeMap<(i64,i64), Option<Vec<u32>>>`. The successor includes the `Rect` retirement derive; the value retirement implementation covers vectors, options, tuples and ordered maps. Section's numeric and cell admission methods return the same erased controlled-retirement frame and progress type as the gesture driver's `Frame`. The gesture module imports `section` into the parent scope used by `pick_retirement`. These checks do not prove all transitive package dependencies, macro expansion, borrow checking, or native behavior.

The unchanged 76-row selected build was not modified and no native job was started. Compiler checking and actual retirement/cancellation execution are still required before treating the successor as buildable.
