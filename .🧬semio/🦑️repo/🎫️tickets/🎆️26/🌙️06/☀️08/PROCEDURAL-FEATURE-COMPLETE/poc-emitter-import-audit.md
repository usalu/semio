# Descriptor emitter import audit

The live runtime actor verifier imports `descriptorEmitterCargoArgumentsV1` from `🔌️plugin/📦️packages/🦀️rust/🖨️describe/🛠️emitter/📋️contract/cargo.ts`, which does not exist. The public package entry at that directory re-exports the canonical `🔌️plugin/🖨️describe/🛠️emitter/📋️contract/🟦️.ts`. That owner index itself re-exports `./cargo.ts`, but the owner directory currently contains only `🟦️.ts` and `🦀️.rs`: the target source is also absent. The B and A snapshots inspected also lack that cargo.ts at either location. Shared delivery had not healed at this observation.

The narrow correct boundary is the emitter contract owner: restore/complete its actual `cargo.ts` from its author or an authenticated source, then change the verifier import to the canonical owner or public explicitly re-exported entry and validate all consumers through normal registered tooling. Merely redirecting the stale import to the owner index leaves the missing transitive module; inventing an implementation would not establish the descriptor Cargo arguments. No source was edited and no import or build was run here.


## Repair and verification

The retained A and B canonical contract files are byte-identical (SHA-256 `87168d3de53049bf870c5a7efe67ed9d857d0544bd90c3d06d9eeed10a081987`). Both define `descriptorEmitterCargoArgumentsV1` inline using `readBuildMode` and the emitter schema binary constant. The live index had moved that sole function to a re-export of a missing `cargo.ts`; the actor separately used the obsolete package path. Restored the exact predecessor function and its two original imports in the canonical extracted `cargo.ts`, and corrected the actor import to the canonical owner. Exclusive creation confirmed the file had not arrived from another worker.

A registered light Bun import failed before repair, then imported the extracted contract, canonical index, actor, and Procedural site script successfully. For prototype and release, both entry points returned equal frozen arrays, respectively `["--profile","prototype","--bin","semio-plugin-describe"]` and `["--profile","release","--bin","semio-plugin-describe"]`. No build was started.
