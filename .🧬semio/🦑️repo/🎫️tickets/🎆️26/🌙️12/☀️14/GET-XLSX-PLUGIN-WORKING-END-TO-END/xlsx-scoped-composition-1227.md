# XLSX-only component runtime parity

The existing XLSX-only prototype kept the six workbook app factories and a declaration of the hosted artifact. Its assembly now also mounts the XLSX runtime, projects the XLSX native codec kind and publishes the hosted workbook catalog using the same owners as the full Office composition. CSV and TSV factories remain outside this candidate.

The candidate retains the same `stdio-office` identity as the existing prototype. It is an exclusive alternative for measurement and development. The trusted release selection remains the full Office component. An independent production component would require its own provenance selection and collision-free hosting, or the Office factory-shard route described in [the transfer audit](xlsx-composition-transfer-audit.md).

The new neutral fixture records six app IDs, the hosted kind and schema, the native kind, plugin identity and hosted catalog topic. The independent Python JSON/TOML oracle reconciled all ten rows with the artifact contract, composition and Office descriptor. Rustfmt parsed the candidate source. The targeted native assembly test and locked workspace metadata request are pending capacity. Browser New, reopen, save and file round-trip for this component, release provenance and cold-transfer size are still unverified.
