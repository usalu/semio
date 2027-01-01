# Fresh emitter rebuild reason

The current log explicitly reports attempt b21b3185-a03e-40ea-a2b7-7b27f6d0fd9f stale: two changed source files, first `🧰️framework/🔨️modules/🛂️manifest/🧱️app-surface/🧭️layout-and-action-resolution/🦀️.rs`. It does not name the second. The older 6eb attempt published successfully for its own cut; that does not establish freshness against the new cut.

`🖨️describe/🛠️emitter/🟦️.ts:179–205` checks retained emitter source and Cargo observations against the selected source root, then invokes the canonical builder on stale inputs. `🥾️prerequisite/🟦️.ts:41–55` returns fresh only for a matching publication, including after a competing publisher completes. Future snapshot cuts can reuse the published emitter when these checks pass; changed inputs and other custody checks can require rebuilding.

Compiler-artifact rows identify packages under distinct snapshot paths 7741b59ae64e and a649582a3749. The log says the current units are not Cargo-fresh, but does not state the per-unit invalidation reason; the path difference alone is not proven to be the cause. No build, process or product source was changed.

## 08:08 fresh lane

The active log reports ten changed emitter source files, first Cargo.lock, and invokes a fresh emitter build. Lane `qc0b5f6` is a new `semio-plugin-describe` lane with product key `c0b5f6581445caa3ad30d5ea685287f03e0c5ad27f2da1a69e5ea99e69165f1c`. Neither the outer log nor its `semio-cargo-logs/cargo-artifacts-YPnPzm.log` exposed explicit unit-cache hit/miss/restore counts at inspection; artifact rows alone do not prove misses. No supported mid-flight reuse change was identified; the held source-attested producer should continue. No build or cache change was made.
