# Placement commit: "pending keyed document original authority disappeared"

## Root cause
Raised in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/♻️cancellation/🎟️issuer/🦀️.rs` (`ToolCancellationIssuer::begin_original`, keyed lease admission). A keyed lease for a document that already has a keyed scope (`existing_document=true`, e.g. the pending `setCamera` / placement operation next to the `interactionSelect` operation that the log shows going `interactive-job.stale` with `lease.cancel`) is admitted over several turns. The pending lease holds no pin on the document's `keyed_documents` entry. When the sibling operation's lease retires in between (`active` reaches 0, the document entry is removed), the next turn looked the document up for its child token and raised InvariantViolated. That poisoned the original turn, so the placement commit, completion effects, progress refresh and tree-window refresh all failed with the same refusal.

## Fix
When the existing document vanished before the pending lease took any authority from it (`pending.token` still unset), the pending lease now becomes a fresh-document lease (`existing_document=false`) and the next turns admit the app-scope document token and the document claim like a first lease. No error, no compat layer.
Not covered (pre-existing, same class, narrower window): the document vanishing after the token was already taken from it (claim and final-insert steps return None or a lost-document refusal).

## Changed files
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/♻️cancellation/🎟️issuer/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/♻️cancellation/🎟️issuer/🧪️tests/📜️contract/🦀️.rs (fixture `begin_keyed`; law `keyed_lease_pending_on_an_existing_document_survives_that_document_retiring_first`)

Rebuild request: 🗑️generated/rebuild-request-place.txt. This is a Rust (hub) defect; the browser scenario needs a hub rebuild.

## Evidence
- \`semio-plugin-operation\` (framework workspace, \`issuer-run.sh iss3\`, capacity-gated): the new law passes, exit 0.
- \`issuer\` filter (iss4): 5 passed, 0 failed, exit 0 (existing issuer laws unaffected).
- The law was not run red against the unfixed code (capacity admission took ~1h per run).
- Browser scenario NOT rerun: Rust defect, hub rebuild pending (rebuild-request-place.txt).
- The armed process3d interaction laws were not extended: the defect sits in the framework issuer (document with a sibling keyed operation retiring mid-admission), which the issuer law reproduces directly.
