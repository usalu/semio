# Replica Engine Split

Blocker: `repo run repo-mcp:install` refused `semio-framework-replica-engine` before the compiler: 10 of 32 files, 267424 of 262144 bytes of authored Rust.

## Cut

Inherent `impl Replica` blocks cannot leave the crate that defines `Replica`, so only code that does not need the whole replica moved. Each block became free functions or state types over the plain parts it touches (settings, store path, manifest, files). No re-exports: every `use` site names the new crate.

| New crate | Folder | Holds |
| --- | --- | --- |
| `semio-framework-replica-engine-authority` | `🔁️replica/🏛️authority` | pure authority verdicts, drop directory, held release verdicts (and their fixture tests); the engine step `reassert_authority` moved to `⚙️engine/🏛️reassert` |
| `semio-framework-replica-engine-retire` | `🔁️replica/🪦️engine-retire` | derivation of retired own packs and their coverage verdict |
| `semio-framework-replica-engine-modules` | `🔁️replica/🧵️engine-modules` | module hold warm-up and the delete and change verdicts |
| `semio-framework-replica-engine-history` | `🔁️replica/📜️engine-history` | store history queries and the reassert queue |
| `semio-framework-replica-engine-drift` | `🔁️replica/🔭️engine-drift` | drift audit cycle checkpoint and held stale put checkpoint |
| `semio-framework-replica-engine-ring` | `🔁️replica/🗃️engine-ring` | recent-hash rings (`Rings`) |
| `semio-framework-replica-engine-compare` | `🔁️replica/🔬️engine-compare` | content compare state and checkpoint |

`Replica.ring`, `ring_tick` and `ring_saved_ms` became one field `rings`. Call sites in the daemon (`authority`) and the engine lib tests were updated directly.

## Registration

Each crate: folder-local `📦️packages/🦀️rust/Cargo.toml`, root `Cargo.toml` and `🧰️framework/Cargo.toml` members, `📋️build-owners.json` entry, path-only `Cargo.lock` package entries and dependent lists (no network).

## Measure

The boundary counts the lib closure of the engine (10 files). Before: 267424 bytes. After: about 229800 bytes, 32 KB under the limit.
