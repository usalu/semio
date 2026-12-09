# Capacity contract narrowing (2026-12-08)

## Problem
`policy_holds` compared the whole capacity schema (137 KB) and policy byte/Value-wise, so any description edit made every native `repo` refuse with `contractChanged`.

## Design (explicit declaration)
- The schema declares `x-contract`, a top-level list of JSON pointers naming the parts that define the ledger, grant, queue and admission contract.
  - Host capacity schema: 41 definitions. Excluded: Messages, LimitsDescriptions, Message, Mapping, GrantLivenessCase, HandoverCase.
  - Disk-watermark schema: /type, /additionalProperties, /required, /properties and all `$defs` except Messages.
- `contract(document)` and `without_annotations(value)` live in `🧬️schema/🦀️.rs` (crate semio-framework-capacity-schema), re-exported as `schema_contract` and `without_annotations` through sampling and gate status (`host_capacity`).
- The projection is `{x-contract, parts}` with `description`, `title` and `$comment` stripped. Verbatim: `const`/`enum`/`default`/`examples` data and names under `properties`/`definitions`/`$defs` etc. A missing declaration or pointer gives `None`, which is refused.
- Policy: compared as the parsed `hostCapacity` value with annotations stripped.
- `SOURCE`/`SCHEMA_SOURCE` byte constants were removed.

## Files changed
- Host-capacity `🧬️schema/🔣️.json` (x-contract), `🧬️schema/🦀️.rs`, `📡️sampling/🦀️.rs`, `🎫️gate/📖️status/🦀️.rs`
- Repo library host-capacity: `⌨️command/🦀️.rs` (policy_holds, contract_holds, test), `💽️disk/🦀️.rs` (policy_holds, contract_holds), `💽️disk/🧪️tests/admission.rs`, `🧹️disk-watermark/🧬️schema/🔣️.json` (x-contract)
- Tests: `🧬️schema/🧪️tests/🔏️contract-vectors.json` (16 language-agnostic cases), `🧬️schema/🧪️tests/🦀️.rs`
- No TS counterpart of the gate exists.

## Results
Not run. `repo capacity run ... repo cargo test -p semio-framework-capacity-schema` fails 5x before compiling with resident-service error 60d57c74: BUILD_OWNER_FAILED for @semio-tech/ui-styling-tokens (missing /package/metadata/semio/cargo-execution), unrelated to this change. Repo-cli and disk tests also pending. No third-party cross-check of the vectors yet.
