# Fleet Status Contract Verification

The repository MCP summary returned a partial fleet status after its older backlog reader panicked on a missing policy limit. The current source and both repository backlog schemas contain every demanded limit. Running the newly published canonical repo executable directly reproduced the partial status without the panic. Its scheduler response contained top-level `machines[0].availableMegabytes`, which the local closed fleet load schema refused. The local scheduler source also omitted that field, while the existing cooldown law required the physical-memory projection and validated it with Ajv and the repository validator.

The fleet load writer and closed schema now carry the optional physical-memory field explicitly. Its focused law passed after reproducing the missing projection. [Implementation and focused test](fleet-load-physical-memory-2026-12-10.md)

The live status probe preceded publication of these changes. Remote availability still requires a successful status against the published contracts. The exact Layout cancellation build uses governed local admission and receives eligible fleet unit-cache hits.
