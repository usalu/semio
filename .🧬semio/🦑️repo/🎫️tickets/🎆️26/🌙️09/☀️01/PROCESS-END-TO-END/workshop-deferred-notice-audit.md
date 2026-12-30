# Deferred packed-load notice

The schema defines closed deferred load events and commands by shared operation, attempt and revision. A single ordered producer must mint an identity unique for the watcher lifetime, advance revisions within attempts, increment attempt for each retry, and stop emitting after terminal. The notice tracks terminal identities until watcher teardown to reject late events. Commands apply to the shared operation, not an individual claimant. The producer must enforce eligibility, exact current attempt, and claimant ownership.

The notice renders separate localized, accessible sections for shared operations. It sends at most one scoped Retry or Cancel for an attempt, provides action feedback, retains keyboard focus during transitions and restores it when the focused notice closes. Existing unscoped bootstrap load notices retain the restart route. No producer opts into this protocol in this change, and no deferred retry or browser acceptance result is claimed.

The schema-first JSDOM test failed before implementation because no deferred notice appeared. Two focused tests now pass, exercising English and German notices, two simultaneous operations, duplicate clicks, stale revisions, terminal tombstones, exact commands and focus. AJV independently validates vectors and checks runtime validators. The existing packed suite passed 23 tests.
