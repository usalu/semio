# Renderer source coherence before the Block release

The OBJ material integration test found a missing shared request activation producer. Two live renderer consumers imported the same absent 🧵️request-activation/🟦️.ts, including the WGPU extension request actor and the React plugin handle. A scoped scan of recently changed renderer TypeScript found those two references and one missing test fixture schema (20261230T035512209Z-42384-0vsm77). The request activation owner is being completed separately under its existing live call sites. It must preserve per-instance cancellation, last-waiter cancellation, late activation settlement, and deterministic retirement for both renderers.

The existing pending-picture neutral MIME suite also had no route in the managed renderer config (20261230T035539021Z-53082-eo4izy). Registered its authored test file in the existing renderer suite. This exposed its absent schema (20261230T035619973Z-66830-kmlb44). Restored the test-owned neutral schema with exact PNG/JPEG MIME mapping, and the managed renderer run passed all eight cases (20261230T035642916Z-73966-rg3v53). The suite uses Sharp for independent actual image bytes and Ajv for the fixture contract. It tests generic or empty MIME, a mounted placeholder, unrecognized and truncated headers, and WebP.


The request activation owner now has per-signal reference-counted trust leases, cancellation invalidation and erasable TypeScript fields. Eight focused tests and strict erasable syntax passed (20261230T040108267Z-46293-iaa10r and 20261230T040108267Z-46294-9bitvg). The broad renderer and framework TypeScript configuration passed once the updated API was visible (20261230T040305092Z-75377-ckg3vt).

The packed deferred terminal notice already accepted a failed stage with a reason at its runtime schema. Its TypeScript union now matches. Eleven managed tests, including the independent Ajv checks for valid and invalid failed events, passed (20261230T040050520Z-41977-rcjrqa).

The integrated mesh-import suite initially exposed a replica update that dropped the standalone OBJ material-library check. Restored the selected-file and drop guard in the live renderer and verified all 44 integration tests (20261230T040356160Z-87711-pwdfzz). The native guard still needs compilation.
