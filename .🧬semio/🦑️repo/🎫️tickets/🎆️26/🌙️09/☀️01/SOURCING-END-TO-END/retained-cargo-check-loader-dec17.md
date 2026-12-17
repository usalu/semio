# Retained Cargo Check Loader

The live native orchestration module statically imported `withRetainedCargoCheckV1`, but neither the live process module nor the held c121 and ddb versions define that export. Its only identified consumer is the MCP release retained-check route. The real request issuer and receipt validation cannot be reconstructed from that missing symbol.

The MCP-specific dispatch now resolves that owner only when the check is requested and rejects an absent or invalid owner before registry admission. It does not produce a checked result or fabricate custody. The live Hub owner and corrected catalog module imported successfully in `20261217T004726232Z-22325-ouuiuz`.

The neutral fixture and SQLite/Ajv test passed in `20261217T004750966Z-22551-ivao7l`; the real absent-owner dispatch refused before admission in `20261217T004807536Z-22723-7s4wh8`. The MCP release retained check remains unavailable until its actual owner is implemented and verified.
