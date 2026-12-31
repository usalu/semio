# Fresh emitter rebuild reason

The current log explicitly reports attempt b21b3185-a03e-40ea-a2b7-7b27f6d0fd9f stale: two changed source files, first `🧰️framework/🔨️modules/🛂️manifest/🧱️app-surface/🧭️layout-and-action-resolution/🦀️.rs`. It does not name the second. The older 6eb attempt published successfully for its own cut; that does not establish freshness against the new cut.

`🖨️describe/🛠️emitter/🟦️.ts:179–205` checks retained emitter source and Cargo observations against the selected source root, then invokes the canonical builder on stale inputs. `🥾️prerequisite/🟦️.ts:41–55` returns fresh only for a matching publication, including after a competing publisher completes. Future snapshot cuts can reuse the published emitter when these checks pass; changed inputs and other custody checks can require rebuilding.

Compiler-artifact rows identify packages under distinct snapshot paths 7741b59ae64e and a649582a3749. The log says the current units are not Cargo-fresh, but does not state the per-unit invalidation reason; the path difference alone is not proven to be the cause. No build, process or product source was changed.
