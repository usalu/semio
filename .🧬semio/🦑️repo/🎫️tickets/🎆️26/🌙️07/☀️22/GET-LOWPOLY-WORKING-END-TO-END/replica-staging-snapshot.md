# Replica staging files in source snapshots

Replica change-set commits temporarily write .<target>.set-<HLC> beside each target before rename. The old native and TypeScript inventory admitted those files and could race their removal, forcing a source snapshot retry. Root files were inventoried separately, so both root, nested and explicitly declared root-input paths needed the rule.

The shared never-input declaration now specifies the prefix, separator, 13-digit time, six-digit counter and bounded lowercase ASCII origin. Both snapshot implementations use this exact file-name grammar, while the source observation filter excludes the same temporary files from directory facts. Near matches and directories remain eligible. The native fixture and the TypeScript inventory parity fixture exercise root and nested cases.

A bounded live TypeScript inventory check passed for root, nested and near-match names; the TypeScript snapshot and observation predicates agreed on all 13 shared cases, as did an independent Ajv JSON Schema pattern. Repo test-file and the exact Rust unit test were submitted but remained queued at the time of writing. A rebuilt repo binary and a native scanner run are required before the official release capture can benefit from the native change.
