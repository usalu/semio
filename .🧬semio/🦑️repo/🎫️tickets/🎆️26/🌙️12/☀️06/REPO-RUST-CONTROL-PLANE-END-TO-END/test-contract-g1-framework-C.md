# Test Contract g1-framework, Fork C

Status: all four cases migrated; **none verified yet**. The machine stayed in capacity wait (`not enough free memory`, 20+ runs queued) for every probe, typecheck and `test-parity` run, so none finished. Treat every "verified" cell as open.

| Case | Oracle | Adapters | Verified | Remaining breach / risk |
| --- | --- | --- | --- | --- |
| `♻️retirement/⏱️work` | `retirement-sqlite` (`bun:sqlite` + Ajv 8.20.0) | TS oracle, Rust subject (`sut`) | no | Rust compile of `catch_unwind` closure and `semio_framework_value_control_contract` link unchecked |
| `🎮️mutation/📦️unpublished-owner` | `unpublished-owner-sqlite` (`bun:sqlite`) | TS oracle, Rust subject (`sut`) | no | derive and crate linking of `semio-framework-value(-derive)` unchecked |
| `🔗️source/🔐️custody` | `clone-source-custody-sqlite` (`bun:sqlite` + Ajv) | TS subject and oracle | no | crate-private Rust law moved to `🔬️unit/🔐️custody` (not a case) |
| `🚪️io/🏛️ownership` | `replication-io-protobufjs` (protobufjs 8.8.1, minimatch 9.0.3, Ajv, node:crypto) | TS subject and oracle, 7 scenarios | no | strict-reason projection of backbone errors and presence `peer` shape unchecked |

## Changes outside the cases
- `🔒️dependencies.json`: protobufjs and minimatch now `test-oracle` with `replication-io-protobufjs`; Ajv gained the three new oracle ids; `bun:sqlite` row added. The baseline diff also contains other agents' concurrent edits.
- `📡️replication/📦️packages/🦀️rust/📜️script.ts`: removed the ownership import and the native unpublished-owner cargo laws (moved into the adapter).
- `🌱️value/📋️project.json`: removed `test-clone-source-custody`. `🌱️value/🧪️tests/🔬️script-commands/🟦️.ts` suite reduced to `std-copy-selection`.
- Shared Rust `Work` helper moved to `♻️retirement/🧪️tests/🔬️unit/⏱️work/🦀️.rs`; 8 `#[path]` consumers updated.
- `$schema` of the four new manifests fixed to the real `🧪️test/🧬️schema/🔣️.json`.

## Next steps
Run `repo tools exec bun -- <ticket>/🗑️generated/test-contract/g1-framework/probe-c.ts <case substrings>` and `repo typecheck --no-importers` on the four `🟦️.ts` adapters once capacity frees, then `test-parity -- quick --case <slug>` per case.
