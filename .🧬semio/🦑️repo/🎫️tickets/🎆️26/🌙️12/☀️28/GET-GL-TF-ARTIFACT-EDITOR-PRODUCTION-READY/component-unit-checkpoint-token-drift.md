# Component unit-cache checkpoint and token drift

Read-only snapshot of the active log at 19:29:58: 752 units processed, 120 fleet reused, 0/2 components staged; emitter attempt b21b3185-a03e-40ea-a2b7-7b27f6d0fd9f had already reported complete/built.

The earliest individual cache checkpoint is a successful `publish` event after `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️core.ts:450–474` verifies eligible outputs and inputs and calls `publishUnitV1`. Units without eligible complete outputs or other required facts are explicitly skipped. The driver's `processed` count is not evidence that every counted unit was published. Unit reuse on an exact fresh run is conditional on cache admission, key and dependency closure; source changes can invalidate affected units and downstream keys. The live log's 120 fleet hits show the mechanism can reuse some units, not which current compiled units will remain available later. A staged/fully published component is a different, later boundary.

The currently published release emitter's Cargo receipt lists the changed `🖱️ui/🎨️styling/🔤️tokens/🦀️.rs` in the styling unit dep-info. `🖨️describe/🛠️emitter/🟦️.ts:186–205` compares its source and Cargo observations to the selected source root before declaring the emitter fresh. The changed consumed file is therefore relevant to that check; the exact next-run outcome was not executed or independently derived from its recorded digests. Both component source receipts already name that file, so a live-source comparison against the obsolete cut should refuse promotion as the coordinator observed.

No process was touched and no build started.
