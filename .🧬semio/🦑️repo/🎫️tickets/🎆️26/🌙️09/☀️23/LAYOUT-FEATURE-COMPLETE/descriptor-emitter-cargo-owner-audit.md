# Descriptor emitter `cargo.ts` owner audit

Read-only audit, 2026-12-27. No product files changed.

Run `20261227T071638147Z` observed the contract barrel importing `./cargo.ts` before that file was present in the retained/live source view. Current live source now contains the canonical file at:

`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/📋️contract/cargo.ts`

It exports the exact authored owner function:

`descriptorEmitterCargoArgumentsV1(mode) => ["--profile", readBuildMode(mode), "--bin", schema.definitions.Protocol.const.binary]`

The schema’s binary is `semio-plugin-describe`; namespace is `descriptor-emitter`.

The caller is the emitter root `.../emitter/🟦️.ts`, which imports the function through `📋️contract/🟦️.ts` and passes it to `buildRepositoryCargoArtifacts` with manifest owner:

`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/📦️packages/🦀️rust/Cargo.toml`

The package is `semio-plugin-describe-emitter`; its `Cargo.toml` library path is the parent `../../🦀️.rs`, while the executable name comes from the schema binary. There is no authored rename or alternate cargo owner. The observed blocker was a transient source-sync/retained-snapshot omission of this one contract file. The narrow repair is to ensure the source snapshot/linker admits `📋️contract/cargo.ts` together with the existing contract barrel; no API change is indicated.
