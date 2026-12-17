# Reserved Paste Exact Route Token

A stale cell route could match the same coordinates after the coordinator restarted its traversal. The worksheet presence layer compared its cached episode, but the coordinator's take and acknowledgement paths still matched by ordinal or coordinates. Reading or releasing the proof similarly depended on the caller selecting the same held route.

The isolated candidate puts the issuing episode in the opaque part of each `PacketRoute`. Taking, borrowing, reading, releasing, and acknowledging a cell require the exact held route. The normal packet close retains its existing private retirement path. The worksheet presence probe now compares the complete route and can drop its separate episode field.

A process-wide atomic counter makes distinct traversals unique even when separate coordinators use the same packet. The beginning of a traversal pays for a single compare-and-exchange attempt. If another traversal wins the counter first, the caller yields with no route installed and retries on a later funded turn. The counter never wraps. These identities are ephemeral and are not written into the workbook or history.

## Evidence

- The staged native smoke and coverage tests were updated to use the exact route token. They passed syntax validation with the candidate. Affected source preimages and candidate hashes are in the generated `exact-route-token/inputs.json` manifest.
- `20261212T225530206Z-96024-97dmdb` executed the exact changed coordinator methods in the worksheet fixture with modeled framework types and the staged parser and route traversal. The test rejected a stale token after a traversal restarted and rejected a same-coordinate token from a second coordinator reading the same packet. Stale take, borrow, scalar read, release, and acknowledge attempts could not consume the current proof. The valid token still read the expected number and allowed the normal sequence.
- SQLite independently agreed on four route identity cases. The fixture still found the same six worksheet presences and exercised the eight-unit worksheet indexing and cleanup path. It does not substitute for the native Cargo packet suite or the mounted Store workflow.
- No live or existing working-overlay source was changed. The new route candidate is isolated from previously queued native runs, which remain necessary for their original source cuts.

The next Store boundary is a real mutation receipt tied to this route and the exact reserved worksheet revision. The packet and index can now carry that identity across turns, but successful release and acknowledgement still need to depend on funded disposition of the resulting Store edit.
