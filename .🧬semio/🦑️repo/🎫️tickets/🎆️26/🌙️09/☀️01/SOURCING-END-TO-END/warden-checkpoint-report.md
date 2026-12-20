# Warden Checkpoint and Handover Repair

The active loop expects V2 checkpoint exports while the implementation exposed V1 only. Added the V2 census projection, ownership links, bounded output and memory category accounting through the existing checkpoint publisher. Restored the handover schema definitions for the owner claim, release and armed messages, using the existing handshake tests and wire shapes.

Restored the missing ownership fixture vectors and carried Windows working-set memory and exact birth through the process census, independently of admission charge.

Verification: Node module imports succeeded and Ajv validated the V2 output. The repo tool ran the Bun ownership and memory suites: 12 tests passed, including simulated Darwin and Windows checkpoint paths, ancestry, budget and memory fixtures.
