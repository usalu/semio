# Hub protected bootstrap schema recovery

The broader release import preflight found the Hub credential-delivery owner importing an absent protected-bootstrap schema and fixture. Both checked replicas also lacked the files. Inclusion in the Architect graph closure is unproven, but the Hub production module and its dependent build/dev entrypoint could not load.

The envelope schema now matches the Native client's closed credential fields and 4,096-byte bound. The generation field references the existing native generation-channel schema, so transport port and capability shape have one owner. The sender also uses the existing 512-byte generation limit. Its token transport, expiry decisions, and native authority checks are unchanged.

The focused suite initially refused the absent schema under `20261227T013900225Z-4337-kbd1d4`. Its repaired run passed seven tests and 50 assertions under `20261227T014013714Z-6766-uw8ys5`, including independent Ajv vectors and synthetic child tests for one-shot framed delivery. No live credentials were used.

The active Architect retry started before this additional repair. Its run is left running until it reaches its own authoritative terminal status.
