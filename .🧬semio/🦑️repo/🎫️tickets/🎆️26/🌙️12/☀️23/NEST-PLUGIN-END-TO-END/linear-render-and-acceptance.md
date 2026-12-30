# Linear rendering, acceptance and export

The canvas borrows solver rows while painting a normal or dragged frame. A drag computes and validates the edited linear plan independently of planar stock and placement data. The renderer prepares the edited curve once and transforms the affected rows directly, preserving the solver frame and the canvas fit. Other panes avoid the drag computation. The actual engine, extracted drag and paint functions, and an independent SQLite check passed the neutral position and frame vectors.

The standalone viewer and editor now share the bounded idle preview. It accepts up to 128 elements and 1,024 target vertices. Bigger unsolved plans still display the target and provide a localized status in the viewer report. The shared engine passed the five boundary vectors, independently checked in SQLite.

The linear run's acceptance gate waits while the solve or its final payload delivery remains pending. Predicate checks passed in the Rust and SQLite harness. End-to-end mounted acceptance remains unverified. For larger jobs whose settlement exceeds the framework limit, the framework can refuse acceptance without finalizing partial data. Finalized frames still depend on retained run state. Saving the frame as part of the artifact across dismiss and reopen requires operation-sized staging, validation against the authored plan and atomic publication. [Durable-result design](linear-durable-result.md).

Final report export reuses a complete, committed solver frame. The report checks roster coverage, target geometry, pins and spacing before export. Older frames carry their source revision, so a curve or stock edit cannot turn a previous committed frame into a current report. A held provisional result is excluded from export and cannot finalize. If there is no finished frame, only the bounded idle preview can supply a report. Focused Rust checks passed stale-geometry, stale-pin, spacing, incomplete-frame and revision cases.

The full native build remains queued, and the Pages folder still holds the previous release. Browser verification and installation of a current-source build remain pending.
