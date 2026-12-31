# Active Fill host next cut

The live host does not yet expose a safe bounded keyed request and acknowledgement path to a resident ToolRun. No production route was enabled in this investigation.

## Resident ingress

The registered ToolRun actions in `⏯️tool-run/🧵️instance/🚀️action-dispatch-and-start/🦀️.rs` apply the fixed control enum to the run ledger. The slot in `⏯️tool-run/⏱️limits-and-job-slot/🦀️.rs` exposes a retargetable job only at a tick boundary, but that job contract contains rebind, hold and reconfiguration rather than a request receiver. Its port drains job-to-host effects as independent effects and has no commit acknowledgement. Admission alone would therefore be unused by the real job and cannot establish cancellation versus commit ordering.

The instance inference session and wait/wake port are registered alternatives, as described in `active-fill-owner-seam.md`. A bounded, paid shared session can retain a run-keyed intent, but its captured identity is not an authoritative live parent-run fence; wake alone has no demonstrated scheduler notification, and neither facility acknowledges durable publication. A real route requires a receiving owner at the run tick boundary, bounded request and acknowledgement custody with paid close, and a scheduler notification with no lost wake. It must serialize cancellation, parent abort/finalization and publication, not substitute a held mutation or effect.

## Retained-command alternative

The existing mounted retained command owns an independent job, captures immutable document and optional ToolRun views, lends the instance owner under its original turn, and sends completion to the mounted typed publication lane. The lane checks captured child-content generation at publication (`🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs:137`) and checks live canonical revision and document generation before the store advance (same file, lines 168–212); durable store publication and its receipt are separately advanced in bounded turns. A route configured to rebase can explicitly adopt a changed document, so Fill must use strict freshness unless its own complete source validation is established.

These checks are necessary but do not establish that the exact parent run is still current, or that a live gesture is absent at the durable linearization point. The immutable captured interaction is not a live gesture fence. Parent abort/finalize or a gesture can occur while completion waits or the store publication advances; a check at command admission or completion receipt would not order those events with commit. The typed completion outbox is a host UI completion witness, not a result delivered to a scoped Fill owner. A safe implementation requires host-owned parent and gesture authority carried through the staged store commit, a single serialization point against abort/cancel and source changes, and a funded acknowledgement carrying committed/conflict outcome. The app must still validate the complete combined layout and supply a paid solver/output owner. A standalone trait or queue would not satisfy the live entrypoints.

## Verification boundary

The existing `fill-lifecycle-cases.json` and oracle specify terminal ordering; a host test must drive actual action admission, retained command and staged publication, including gesture begin/release during preparation, linked child change, parent generation change, abort/cancel on each side of commit, duplicate request and acknowledgement, and one undoable event with parent rebind. It must assert the real store and job, not a separate state machine. No code change or build was made; this report is a next-cut authority analysis rather than implementation or mounted evidence.
