# Draw same-tier preview supersession audit

## Finding

A measured canvas pane can change the selected raster assets while the requested detail tier remains 3072 pixels. If asset A's refinement is already running and the pane moves or zooms so that only asset B needs detail, the current scheduler does not supersede A. This is a source-level finding; no browser timing or runtime reproduction was performed in this audit.

The active Draw editor computes a fresh union of per-pane raster selections in `✏️editor/🖥️play-app/🦀️.rs:237–255`; `🔍️raster-quality/🦀️.rs:84–135` selects assets using the pane bounds and projected density. `🧵️mounted/🦀️.rs:398–445` receives that selection. A running candidate's budget retains its own `RasterDemand` (:87, :424), and `RasterDemand::covers` can compare asset sets (:76–84), but the running decision (:428–440) passes only tier and boolean state to `quality_decision` (:383–386).

A concrete transition is:

1. A and B are different downsampled assets in the same scene; the 2048-pixel baseline is visible. The current measured pane requests `Assets({A})`; its 3072-pixel candidate is installed and starts.
2. Before it finishes, a committed camera/viewport change at the same detail tier requests `Assets({B})`, with no displayed detail lane covering B. `visible` is the baseline side, `running` is true, and `quality_decision` returns `running` without comparing A's running demand to B. The branch at :438–440 returns without updating the running owner or requesting cancellation.
3. The A job may continue its decode, resampling and publication while B remains at baseline. Publication (:268–289) checks semantic scene identity and candidate ownership, but no current raster-demand generation or coverage; therefore, absent another cancellation, A may become the displayed detail lane although B is the latest requested set. A subsequent render may schedule B; this audit does not establish whether or when that wakeup occurs in the actual browser.

The existing reversal test `🧪️tests/🔬️unit/🦀️.rs:391–415` covers detail-to-baseline cancellation. The two-asset test (:443–495) requests A and then B only after each preceding job completes. Neither proves in-flight same-tier A-to-B turnover. The browser pan/decode acceptance in `draw-preview-pan-admission-dec30.md` concerns Canvas image-decode admission after a viewport change, not this native refinement owner.

## Proposed fix and proof

Track the latest pane-union demand separately from document identity. Compare the running candidate's retained demand with it: a candidate that covers the new set may continue; otherwise cancel and retire it, reserve or wake a candidate for the current set, and keep the last complete visual throughout. Recheck current demand ownership before publishing, so a late A completion cannot replace the lane after B becomes current. Preserve existing per-asset budget, stale-document, close and multi-pane union behavior; a pending but not yet installed budget already updates at :437. The retry path must wake B when retiring A releases a scarce shell without requiring an extra gesture.

Add a funded native test using the existing two-asset fixture: pause A during actual refinement, submit B at the same tier, assert A receives `CancelJob`, release its late completion and prove it cannot publish, then drive B to completion and verify its raster source and unchanged baseline geometry. Cover A-to-{A,B}, an already-covering running set, quick A-B-A, no free shell, two-pane union, and document close/revision change. Separately, a source-pinned real editor journey should hold A's refinement, pan or rapidly zoom to B, release A and observe B sharpen first while the baseline stays visible; the current single-pan image-decode acceptance does not prove that workload.

## Implementation and verification status

The mounted instance retains the latest asset demand separately from semantic scene identity. A running refinement continues if its captured asset set covers that demand; an obsolete one is cancelled and a current candidate is reserved, or a retry is armed if no shell is free. Pending work is retargeted before spawn. Each worker turn checks the current demand before any further refinement or publication, including the case where the old owner was checked out when the demand changed. A changed demand clears an earlier budget refusal. Existing complete visual and publication stay visible until the replacement publishes.

The neutral `🧪️tests/🔣️raster-supersession.json` and funded mounted Rust tests cover disjoint and expanded sets, identical and covering sets, no-shell retry, checked-out owner and late completion, A→B→A, close and revision supersession. Both edited Rust files parse without error under the repository's existing tree-sitter-rust grammar. Two `repo test-rust` requests were submitted for these and related existing reversal/retry tests, but remained queued for host capacity; no compilation or runtime test pass is claimed. Rustfmt was unavailable in the installed stable toolchain. Blocker `g1-m10-1103` records the test-admission delay.

One targeted `repo test-rust` request timed out after 300 seconds without returning a result. Further requests including the added cleared-demand case remain queued. This is not a test pass or failure.
