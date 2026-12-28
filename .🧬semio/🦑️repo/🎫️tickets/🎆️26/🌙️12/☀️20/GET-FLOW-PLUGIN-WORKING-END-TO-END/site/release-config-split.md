# Flow release configuration boundary

The shared Vite builder now accepts the activation factory as an option. The canonical serve wrapper supplies it; the release entry does not import it. Flow supplies the same contribution options to both entrypoints. The contribution schema, loading, release source inference and both distribution consumers select the authored release config; the generic build fallback also selects the release entry. Build-mode behavior is shared, while serve keeps the activation plugin.

## Authored paths

Relative to `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev`:

- `🏗️builder/🌐️vite/{🟦️.ts,📦️release.ts,🧪️tests/🟦️.ts}`
- `🧩️contribution/{🧬️schema/🔣️.json,🧬️schema/🟦️.ts,📥️loading/🟦️.ts}`
- `🚚️distribution/{📜️script.ts,🏗️compiler/🟦️.ts}`
- Source inspection test paths: `♻️activation/📂️paths/📸️source-cut/🧪️tests/🟦️.ts`, `🔌️vite-plugins/🕸️lazy-engine/🧪️tests/🟦️.ts`, `🔌️vite-plugins/🚀️activation-vite-plugin/🧪️tests/🟦️.ts`, `🧪️tests/🔤️wgpu-runtime-assets/🟦️.ts`, `🧪️tests/🧹️capability-policy/🟦️.ts`, `🏗️builder/🌐️vite/📥️artifacts/🧪️tests/🟦️.ts`, `🧪️tests/🧪️ticket-owned-browser-host-staging/🚚️vendor-transport/🟦️.ts`.

Relative to `✏️s/🧑‍💻dev/🎭️variants/🌊️flow`: `🏗️builder/🌐️vite/{🟦️.ts,🧩️common.ts,📦️release.ts}` and `🧬️schema/🔣️.json`.

Relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🎮️playground-targets`: `🎯️release-source.mjs`, `🧪️release-source.json`, `🧪️tests/release-boundary.json`, `🧪️tests/release-boundary.test.ts`.

## Evidence and limits

- Red before implementation: run `20261227T021952104Z-54731-2bez6o`, missing release contribution field.
- Final focused run `20261227T024035621Z-9940-5p7rrj`: 22 passed, 62 assertions. The neutral fixture checks the contribution schema and owner containment, actual release source inference, and the real source walker on the release config. Esbuild independently checks that the serve config reaches the activation shell and the release config does not; the shell literal references the activation runtime. The real config-only source walk reported 3,537 rows and excluded that runtime.
- Full three-entry source walk with the actual registered generated-output resolver, run `20261227T023753831Z-2989-tla8ns`, stopped at absent `World3dHost/🧱️instance-layers/🧬️component-preview/🟦️.ts`, imported by `instance-layers/🟦️.tsx`. This is a separate real missing owner; no dependency was hidden. The earlier missing staged-replacement helper was separately restored by the release owner. This test does not establish a successful complete target closure or product release.
- Additional source-inspection run `20261227T023007778Z-82756-d2i25y` had 11 passes and three failures from existing peer source drift: two activation runtime source-shape assertions and one lazy-engine branch assertion. The lazy-engine assertion was updated to the current branch; it has not been rerun. The activation runtime assertions remain unresolved and were not weakened.
- No promotion, host restart or site build was performed in this lane. Actual release acceptance remains the release owner’s work.

## Activation assertion follow-up

The focused activation test reproduced two stale source assertions in run `20261227T024440900Z-20575-k927op` (4 passed, 2 failed). The current runtime owns two separately awaited child invocations and compiler controls: a cancellable scoped roster operation and a cancellable lazy activation operation. Its shared cut-aware source resolver returns the replay root when there is no cut demand. Updated `🧑‍💻dev/🔌️vite-plugins/🚀️activation-vite-plugin/🧪️tests/🟦️.ts` checks each child, signal, awaited callback, control and purpose, and exercises the real replay root resolver while retaining replay no-recovery/no-prefetch and async installation assertions. Run `20261227T024512838Z-21962-089nzy`: 6 passed, 45 assertions. These are source-shape assertions plus the real resolver; they do not instantiate the full activation server or demonstrate that the missing live-catalog peer modules can load.

## Full source walk after component-preview owner

After the release owner restored the real World3d component-preview owner, run `20261227T024748869Z-28646-9kzefa` walked all three declared Flow release entries using the actual taxonomy generator contracts and registered generated-output resolver. It passed with 5,122 closure rows and encountered no further missing dependency. This is source-walk evidence, not a release build or product acceptance.

## Later live source walk

The missing `🧑‍💻dev/🚚️distribution/🗜️payload/🟦️.ts` arrived live at 04:05:00Z, after the immutable distribution run `20261227T035903945Z-5994-ij3wjs` captured its checkout. The live file exports the worker’s required core compiler. The previous related gzip loader remains in `🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️cores/🟦️.ts`; its contract is not identical to the new self-contained worker helper.

Live generated-owner-aware source walk including all three Flow release entries and the explicit actor worker, run `20261227T040612263Z-21160-6h3svw`, stopped at absent `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧹️sweep/🟦️.ts`, imported by `🌳️Tree/⚡️actions/🟦️.tsx`. The original three entries alone reproduce that missing edge in `20261227T040723985Z-23818-7k4xkz`. The importing action describes a drag across rows applying a toggle in one dispatch; the missing type, attributes and pointer handling are not otherwise declared by the bounded source scan. No snapshot or production file was changed in this investigation.

## Direct distribution regression

The live direct BuildScript had reverted to the serve config while its contribution schema, Flow declaration and compiler consumer retained the release split. The existing release-boundary test now extracts and evaluates the actual `buildViteArtifact` config expression: red `20261227T040922537Z-28235-0j43fj` selected serve, and green `20261227T040936505Z-28670-h2v4tf` passed seven assertions for the authored release config, contribution fallback, generic release fallback, native loader and compiler selection. The BuildScript’s config expression was restored without changing its local-site, invocation, authority or native loader behavior. No site build or browser acceptance was performed in this check.

## Source walk after Tree sweep owner

After the Tree sweep owner landed, the generated-owner-aware Flow release walk with the explicit actor worker, run `20261227T041144630Z-33194-uobvtk`, stopped at absent `🌐️World3dHost/🎨️mesh-render/📦️mesh-body/🟦️.ts`, imported by `🧱️mesh-parsing-and-residency/🟦️.ts`. That caller needs `decodeWorldMeshData` for both content-store and inline mesh records before record mode selection. The importer was last modified at 03:45:00.741Z; the live mesh-render owner directory remains absent. No implementation was authored in this diagnostic.

The authenticated retained Dec26 cut has no `📦️mesh-body` owner or prior inline decoder: its mesh resolution passes the content body or inline numeric-array data through directly. Live `WorldMeshData` still specifies numeric arrays, while the new importing module reads `record.mode` and `data.mode` which are not declared by that type. The located base64 positions/indices belong to separate point-cloud and brush registration lanes. No historical owner was found in the local git log for this path. These sources do not establish the missing decoder’s new wire contract; no pass-through placeholder was added.

## Fleet source reconciliation and current walk

After the coordinator recovered mesh-body and metadata from authenticated peer bytes, this lane recovered only missing files using two agreeing fleet reads, byte count and SHA-256 verification, ticket staging and an exclusive hard link: `🔌️PluginRuntime/🤫️commit-order/🟦️.ts` (`bb40803dd23f093265c7b9f94b8c62aec9a74ac9b72d9fbf7e922fceb084eb70`), `🌐️World3dHost/🎞️rig/🔲️drawn/🟦️.ts` (`5da60678db0edea7a07b45c1b78ffd162a7bd8251e318204034fb62b6c793b6c`), and `🌐️World3dHost/🎨️mesh-render/🖼️image-store/🟦️.ts` (`1463437f74df536f6135dbb8bc800b0580240d47070d3503a7fe7e575964ffec`). Rig lane, deformed surface raycast and DocumentLibrary schema arrived locally while checking peers; existing files were preserved and their hashes matched the agreeing peers. The coordinator separately recovered the repo received-pool.

The three-peer-authenticated scene schema contains new mesh typed buffers, morph targets, material/image records and mesh modes; only those verified blocks were merged, preserving other local source. Focused red `20261227T044313838Z-22680-rqt55v` and green `20261227T044345917Z-24164-ac3zqu` exercise the schema surface and recovered body decoder against a Three.js geometry oracle (two tests, 23 assertions). Peer schema also carries instance and environment hunks not merged here. The decoder references an authored mesh-body fixture absent locally and on the checked server fixture listing; the ticket fixture is an independent focused case, not that peer fixture.

Final bounded generated-owner-aware source walk for all three Flow release entries plus the explicit actor worker passed with 5,187 closure rows in `20261227T045004137Z-40460-zg4lb3`. This proves only source resolution, not named exports, Vite build, descriptors or browser acceptance.
