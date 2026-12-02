# Original Succession Transport

The shard transport now authenticates stock succession against the exact pending closure keyed by operation before falling back to the active actor, checking worker, actor ID, activation generation, operation and original generation. The original admitted object goes to the existing stock owner. A newer activation with the same actor ID cannot replace the old closure. The worker, bridge and disposal policies are unchanged.

The actual `ShardRequestTransport` law uses a neutral JSON fixture, Ajv schema validation and an Immer-produced expected result. Eight cases cover active, closing, replacement activation and mismatched actor, activation generation, operation, original generation or worker. Before the change the closing case failed; after the change all eight pass. `repo test-file` passed `succession.test.ts` (1 test, 0 failures). The ticket-owned `succession-transport-law.ts` is an additional lightweight entry to the same law. No native build ran.
