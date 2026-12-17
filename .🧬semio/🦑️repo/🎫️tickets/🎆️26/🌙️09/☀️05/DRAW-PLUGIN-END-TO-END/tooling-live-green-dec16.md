# Live Green Generation Tooling Check

The live green-generation module and schema are the pre-signing versions. The current green client and signed tests import symbols absent from that module, so reinstall remains blocked by a source inconsistency.

A signed-receipt candidate exists in `26/12/08/CLEAR-WORKFLEET-BLOCKERS/fwc-drafts/final/green-generation.ts` and `schema.json`, last modified 17:22 on December 16. It verifies the publisher and exact receipt via a module-owned verification set. It computes payload identity over all artifact names, hashes, and sizes, unlike the binary-only identity described by `green-generation-reinstall-dec16.md`. Its schema currently contains duplicate `dispatcher` keys; the later one constrains the dispatcher name. This candidate appears actively maintained by the fleet work, so it was not copied into the shared live tree or tested as though integrated.

The live tree needs a coordinated integration of the signed source and schema followed by the green-generation, green client, and release suites, then a repo reinstall and broker protocol check. No code or broker state was changed in this check.
