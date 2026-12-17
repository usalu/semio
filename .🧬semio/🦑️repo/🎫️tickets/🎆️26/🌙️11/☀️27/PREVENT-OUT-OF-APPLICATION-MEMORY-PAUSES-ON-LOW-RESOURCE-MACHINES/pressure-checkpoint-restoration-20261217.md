# Pressure checkpoint restoration

The warden loop imported `📸️pressure-checkpoint/🟦️.ts` but the module was absent. Its path was not present in the 4,606 replica lost records checked or the retained cuts available at the time. The existing warden schema declares the checkpoint fields, 30-second buckets, 21 slots per level, 16-row limits and 4096-byte maximum.

Restored the owner at `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/📸️pressure-checkpoint/🟦️.ts`. It writes one atomic, serialized snapshot per time bucket and level, limits and orders subject and grant records, omits command and owner text, and rotates slots. Asynchronous failures are observed by the loop and the failed bucket can retry; pressure decisions, admission, handover and process signalling remain in their existing owners.

Added the neutral fixture and Python oracle plus focused tests in `📸️pressure-checkpoint/🧪️tests/{🔣️.json,🐍️.py,🟦️.ts}`; the tests validate the warden schema, ordering, byte bound, serialization, 21-slot rotation and failure/retry. Both tests passed. A direct pinned Bun import of the actual warden loop returned a function. No compiler, daemon restart or live pressure action was started.
