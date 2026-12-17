# Mounted download transport

The retained-turn actor now funds each mounted download call against its own source, verifies the issued receipt before returning, and normalizes tagged optional chunk values. The mounted operation remains distinct from the issuing actor operation. The component bridge, shard worker and client carry the addressed instance, operation, range and action. Close and cancel use cleanup funding; cancellation is only observed between turns.

The self-issued browser child uses the same funding boundary. The separate direct child dispatch and action service are owned by the parallel agent.

- Retained-turn suite and neutral JSON fixture validated with Ajv: 22 passed, run `20261213T215140136Z-91211-ky00f9`.
- Registered shard client, generated component bridge with staged budget and generated worker witnesses: 3 passed, run `20261213T215105872Z-90800-vx50yb`.
- Actual browser UI and native mounted service integration remain separate owner work.

The typed handle generation is now carried immediately after operation ID, as a u64. The generation-aware retained-turn suite passes 23/23 (`20261213T215724088Z-95353-ne9254`); all three generated bridge, worker and client witnesses pass (`20261213T215724086Z-95352-7hwqh4`) and assert generation survives the crossing.

Correction: the logical mounted operation generation is a full u64, including zero; it is distinct from the issuing actor turn generation. Read, close and cancel request length 0, acknowledge takes 1–4096, and the read response is bounded independently by the 4096-byte data page. Final actual generated bridge, worker and client witnesses pass 3/3 with generation 0 and a nonempty read (`20261213T222300126Z-17572-kymhu6`), including invalid and valid acknowledgements.
