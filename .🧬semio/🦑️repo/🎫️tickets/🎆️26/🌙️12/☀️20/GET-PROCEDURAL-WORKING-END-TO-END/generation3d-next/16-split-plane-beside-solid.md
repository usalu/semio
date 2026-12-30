# 16: split and section with a plane beside the solid

**Changed.** A plane that misses or only touches the solid splits into the whole solid and an empty side; `split.plane-misses-solid` is gone. `StageOutput::Solids` is now `Sides([Option<SolidId>; 2])`; `split_solid_by_plane` returns two `Option`s; the engine registers an empty side as an empty compound. New `BooleanAdjustment::PlaneBesideSolid` (`split.plane-beside-solid`, en/de), returned by `Brep::split_fit_sync` and `Brep::section_fit_sync`.

**Notes.**
- Section already returned empty or the touching face; a touching face is the exact section and carries no notice.
- The flow operator's certified split (`native-registry/…/plane-split`, box, cylinder, cone) still refuses a plane that is not strictly inside: not changed here, it needs an empty certified boundary.
- No UI reads `*_fit_sync` yet.
- `⚙️engine/🧠️native-registry/⏱️operation-jobs/🦀️.rs` still names `StageOutput::Solids`; nothing includes it, so it was left alone. If it is wired in, update both match arms.
- Other boolean gaps: see 15.

**Tests.** `plane-cuts` fixture and Rust test. Needs a verdict: `semio-framework-3d-brep-boolean`, `-construction`, `-engine`, `plane-cuts` TypeScript. **Never executed.** Applies after 15.

**Still to wire** onto the shared contract (`00-result-notices` did not exist when this finished): the `BooleanAdjustment` of `Brep::split_fit_sync` and `Brep::section_fit_sync`, and the same notice for the retained `operation_job_sync` path, which reports nothing yet.
