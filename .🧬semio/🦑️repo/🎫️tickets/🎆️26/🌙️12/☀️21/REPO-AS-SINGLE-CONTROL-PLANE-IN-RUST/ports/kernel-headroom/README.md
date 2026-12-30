# 📏️ Kernel headroom: cut three import edges

Bound and share are unchanged (64 MiB, 3/4 → mark 50,331,648 bytes). Target: every kernel ≤ 45,298,483 (10 % below the mark).

## Result (bytes / files sealed, installed packages included)

| kernel | before | after |
|---|--:|--:|
| dependencies | 50.19 MB / 5086 | 42.41 MB / 4137 |
| runtime | 50.58 MB / 5138 | 42.80 MB / 4189 |
| graph-current | 50.21 MB / 5090 | 42.43 MB / 4141 |
| graph-pinned | 46.66 MB / 4673 | 12.82 MB / 1094 |
| utility | 51.87 MB / 5232 | 44.10 MB / 4283 |
| cache | 50.18 MB / 5084 | 42.41 MB / 4135 |
| cache-ledger | 50.43 MB / 5117 | 42.66 MB / 4168 |
| task | 50.45 MB / 5121 | 42.68 MB / 4172 |

The closure kernels test passes 8/8 on the changed tree (it was red on every kernel).

## Start: sealing each kernel (seconds, best / median of 3)

Fresh Bun process per run, `captureNxAuthorizerSourcesV1` without memo, before = live tree, after = changed copy, on a loaded machine (load average about 16), so only the best values are comparable. This is the sealing step of a cold start, not a whole command; a warm start served from the capture memo was not measured.

| kernel | before | after |
|---|--:|--:|
| dependencies | 6.2 / 6.4 | 5.2 / 5.8 |
| runtime | 5.1 / 6.3 | 4.3 / 6.5 |
| graph-current | 5.1 / 6.3 | 4.3 / 6.0 |
| graph-pinned | 5.0 / 8.1 | 1.2 / 1.5 |
| utility | 6.4 / 6.9 | 5.5 / 6.4 |
| cache | 5.6 / 6.9 | 4.6 / 6.0 |
| cache-ledger | 5.8 / 6.7 | 5.0 / 6.0 |
| task | 6.3 / 7.8 | 5.8 / 7.4 |

## The edges

1. **Layering inversion.** `⚡️caching/…/🌱️birth/🎟️mcp.ts` imported the dev command's birth module for three pure argument readers, so every cache store pulled in the whole dev world. They now live in the leaf `🛠️dev/🌱️birth/📨️mcp/🟦️.ts`.
2. **One function carried the playground.** `withOwnedPlaygroundOverlayChildV1` (the only user of the component demand producer, the retained browser source and the successor host) moved from `📸️cut/🟦️.ts` to `📸️cut/🧒️child/🟦️.ts`. The cut module now exports one accessor, `requireOwnedPlaygroundOverlayOwnerV1`, for what that function read from the private maps.
3. **Every script provider was sealed everywhere.** `ComputedImportSites` now names for each provider root the port module whose token leads to it (`ports`). A capture holds the root only when it holds the port, so a kernel that cannot name `extension-package` no longer seals the plugin store. New law: designation + TypeScript parser as independent oracle.

13 `ComputedImportSites` rows belonged to files that only edge 1 had dragged into a command closure; they are removed.

## Guards

- `📏️kernels` test added to suite `build-source-tree`.
- Install preflight warns (`headroom`, does not refuse, en/de) for every kernel above its share; test counts the fixture independently with Python.

## What brought the growth since 19 Dec

The cuts do **not** remove that growth: of the 7.8 MB that leave the runtime kernel only 33 kB are new since 19 Dec. They are older edges. The growth itself (shared schemas and catalogue, remote execution, sidecar, cleanup, snapshot blessing) is still sealed; the first table lists it.

### The 20 files that grew the runtime kernel most (new files count in full)

| # | file | bytes | grown since 19 Dec | import chain (from the kernel entry, last five) | kernels before → after | sealed at start after the cut |
|--:|---|--:|--:|---|:-:|:-:|
| 1 | `🤝️shared-worktree/🎣️tiers/🧬️schema/🔣️.json` | 196,508 | +59,622 | 🌐️remote-execution/⌨️command > 🔬️checkout-test/👷️worker > 🔬️checkout-test/🧭️replica > 🤝️shared-worktree/🩺️attest > 🤝️shared-worktree/🎣️tiers | 8 → 7 | yes |
| 2 | `L/🏗️build/⚙️operations/🔣️catalog.json` | 312,639 | +52,323 | ⌨️command/⚙️runtime > 🏗️build/🧭️invocation | 8 → 8 | yes |
| 3 | `🌐️remote-execution/🛰️sidecar/🎛️runtime/🟦️.ts` | 49,484 | new 49,484 | ⌨️command/⚙️runtime > 🌐️remote-execution/⌨️command > 🔬️checkout-test/👷️worker > 🔬️checkout-test/🧭️replica > 🌐️remote-execution/🚢️status | 8 → 7 | yes |
| 4 | `🕰️generations/🗣️messages/🧬️schema/🔣️.json` | 47,150 | new 47,150 | ⌨️command/⚙️runtime > ⌨️command/🔎️graph-query > 🔎️graph-query/🎨️result > 🕰️generations/🗣️messages | 8 → 8 | yes |
| 5 | `🕸️graph/🏭️native-producer/📖️texts/🔣️.json` | 42,964 | new 42,964 | ⌨️command/⚙️runtime > ⌨️command/🔎️graph-query > 🕸️graph/🚪️admission > 🏭️native-producer/📖️texts | 8 → 8 | yes |
| 6 | `🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json` | 154,468 | +31,749 | ⌨️command/⚙️runtime > 🧾️process-matrix/🚦️readiness > 🛰️sidecar/🚦️ready > 🧺️fleet-collect/🔌️real > 🧺️fleet-collect/🏗️build-outputs | 8 → 7 | yes |
| 7 | `🚀️offload/🛰️remote-operation/🧬️schema/🔣️.json` | 57,208 | +31,419 | ⌨️command/⚙️runtime > 🌐️remote-execution/⌨️command > 🌐️remote-execution/🛰️agent > 🌐️remote-execution/👷️worker | 8 → 7 | yes |
| 8 | `💾️storage/🧹️cleanup/🎛️command/🟦️.ts` | 219,701 | +31,185 | ⌨️command/⚙️runtime > 🧰️tool-setup/⌨️command > 🍎️substrate/🌱️partition | 8 → 8 | yes |
| 9 | `🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts` | 305,465 | +25,649 | ⌨️command/⚙️runtime > 🧾️process-matrix/🚦️readiness | 8 → 7 | yes |
| 10 | `M/🧪️test/🧫️fixture-update/🟦️.ts` | 25,350 | new 25,350 | ⌨️command/⚙️runtime > 🏃️task/🤝️shared > 📸️snapshot/🏃️execution > 🏗️build/📸️snapshot > 📸️snapshot/🥂️bless | 8 → 7 | yes |
| 11 | `📸️cut/🔗️dependencies/📦️materialize/🟦️.ts` | 21,399 | new 21,399 | ⌨️command/⚙️runtime > ⌨️command/🏃️invocation > 🏛️sealed/📥️execution > 🤝️runtime-exec/📤️holder > 📸️cut/🌱️bootstrap | 8 → 7 | yes |
| 12 | `🔌️mcp/📥️installation/🛬️adoption/🟦️.ts` | 21,190 | new 21,190 | ⌨️command/⚙️runtime > ⌨️cli/🔌️ports > 💻️client/🔌️mcp > 🔨️build/📦️release | 8 → 7 | yes |
| 13 | `🏗️build/🧹️cache-gc/🏃️runner/🟦️.ts` | 79,833 | +20,892 | ⌨️command/⚙️runtime > 🏃️task/🤝️shared > 🏗️build/🕸️graph > 🕸️graph/🕰️host > 🚢️fleet-status/📥️readers | 8 → 7 | yes |
| 14 | `R/🤝️shared-worktree/🎣️tiers/🟦️.ts` | 88,329 | +20,642 | ⌨️command/⚙️runtime > 🌐️remote-execution/⌨️command > 🔬️checkout-test/👷️worker > 🔬️checkout-test/🧭️replica > 🤝️shared-worktree/🩺️attest | 8 → 7 | yes |
| 15 | `🛰️sidecar/🚦️ready/🦀️native-source/🟦️.ts` | 23,076 | +20,556 | ⌨️command/⚙️runtime > 🧾️process-matrix/🚦️readiness > 🛰️sidecar/🚦️ready | 8 → 7 | yes |
| 16 | `🏗️build/🏃️execution/🧬️schema/🚀️direct-run.json` | 19,133 | new 19,133 |  | 7 → 7 | yes |
| 17 | `🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts` | 399,520 | +18,700 | ⌨️command/⚙️runtime > 🏃️task/🤝️shared > 🏗️build/🚀️bootstrap | 8 → 7 | yes |
| 18 | `M/🧪️test/🧫️fixture-update/🔣️.json` | 17,424 | new 17,424 | 🏃️task/🤝️shared > 📸️snapshot/🏃️execution > 🏗️build/📸️snapshot > 📸️snapshot/🥂️bless > 🧪️test/🧫️fixture-update | 8 → 7 | yes |
| 19 | `🧷️sidecars/🕸️mesh/🔎️holder-census/🟨️.mjs` | 16,222 | new 16,222 | ⌨️command/⚙️runtime > 🧾️process-matrix/🚦️readiness > 🛰️sidecar/🚦️ready > 🧹️disk-recovery/🔌️real > 🕸️mesh/🚨️emergency | 8 → 7 | yes |
| 20 | `M/🏃️process/🔎️holder-census/🟦️.ts` | 15,651 | new 15,651 | ⌨️command/⚙️runtime > 🌱️birth/♻️retire > 🌱️birth/♻️retire | 8 → 8 | yes |

### The 20 largest files the cuts take out of the runtime kernel

| # | file | bytes | grown since 19 Dec | import chain (from the kernel entry, last five) | kernels before → after | sealed at start after the cut |
|--:|---|--:|--:|---|:-:|:-:|
| 1 | `🧬️contract/🧵️retained/💾️resident/🟦️.ts` | 140,673 | +0 | 📦️packages/🟦️typescript > 📦️packages/🟦️typescript > 🎠️kernel/🚦️activation-reason > 🟦️typescript/📮️shard-client > 🎭️actor/📮️shard-client | 8 → 0 | no |
| 2 | `🔍️discovery/🕸️runtime/🔎️verification/🟦️.ts` | 107,724 | +0 | 🛠️dev/🌱️birth > 🎮️playground/🧱️stages > 🎮️playground/🧱️stages > 🧱️stages/🏭️handlers > 🛠️dev/🎮️playground | 8 → 0 | no |
| 3 | `🎛️commands/🛠️dev/🎮️playground/🟦️.ts` | 86,091 | +3,299 | 🍎️substrate/🌱️birth > 🛠️dev/🌱️birth > 🎮️playground/🧱️stages > 🎮️playground/🧱️stages > 🧱️stages/🏭️handlers | 8 → 0 | no |
| 4 | `L/🔍️discovery/🧾️schema-scope-catalog/🟦️.ts` | 78,587 | +0 | 🎮️playground/🧱️stages > 🎮️playground/🧱️stages > 🧱️stages/🏭️handlers > 📡️scan-feed/⚛️react > 🟦️typescript/📇️inventory | 8 → 0 | no |
| 5 | `🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts` | 77,805 | +9,225 | ⌨️command/⚙️runtime > 🎛️dashboard/📦️installation > 📦️artifacts/🏗️native-build > 🛠️dev/📸️cut > 🧩️demand/🏭️producer | 8 → 0 | no |
| 6 | `M/🚪️io/🧬️schema/🔣️.json` | 72,640 | +3,540 | 🏗️build/📋️plan > 🟦️typescript/🎮️playground > L/🎮️playground > 📦️packages/🟦️typescript > 📦️packages/🟦️typescript | 8 → 0 | no |
| 7 | `🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts` | 67,489 | +747 | ⌨️command/⚙️runtime > 🍎️substrate/🌱️birth > 🍎️substrate/🌱️birth > 🍎️substrate/🌱️birth > 🛠️dev/🌱️birth | 8 → 0 | no |
| 8 | `L/🧹️normalization/🛟️recovery/🟦️.ts` | 57,706 | +0 | 🧹️normalization/🦀️rust-reference-graph > 🧹️normalization/❄️frozen-evidence > 🧹️normalization/📃️plan-document > 🧹️normalization/🗃️affected-state > 🧹️normalization/🔄️journal-reconciliation | 8 → 0 | no |
| 9 | `L/🕸️dependencies/📇️inventory/🟦️.ts` | 57,318 | +0 | 🎮️playground/🧱️stages > 🎮️playground/🧱️stages > 🧱️stages/🏭️handlers > 📡️scan-feed/⚛️react > 🟦️typescript/📇️inventory | 8 → 0 | no |
| 10 | `M/🎁️packs/🟦️.ts` | 55,446 | +0 | 📦️artifacts/🏗️native-build > 🛠️dev/📸️cut > 🧩️demand/🏭️producer > 📦️model/👓️reading > ✅️catalog-verification/🧬️descriptor-pair | 8 → 0 | no |
| 11 | `🕸️runtime/🎭️selection/🧬️schema/🔣️.json` | 54,452 | +0 | 🎮️playground/🧱️stages > 🎮️playground/🧱️stages > 🧱️stages/🏭️handlers > 📡️scan-feed/⚛️react > 🟦️typescript/📇️inventory | 8 → 0 | no |
| 12 | `🧵️retained/📦️wire/🧾️typed/🟦️.ts` | 54,404 | +99 | 🎠️kernel/🚦️activation-reason > 🟦️typescript/📮️shard-client > 🎭️actor/📮️shard-client > 🧵️retained/🏘️instance > 🩹️operations/📥️wire | 8 → 0 | no |
| 13 | `M/🚪️io/🪶️sqlite-snapshot/🟦️.ts` | 53,419 | +0 | 🏗️build/📋️plan > 🟦️typescript/🎮️playground > L/🎮️playground > 📦️packages/🟦️typescript > 📦️packages/🟦️typescript | 8 → 0 | no |
| 14 | `M/🌱️value/💾️resident/🟦️.ts` | 52,814 | +0 | L/🎮️playground > 📦️packages/🟦️typescript > 📦️packages/🟦️typescript > 🎠️kernel/🎛️activation-registry > 🟦️typescript/💾️resident | 8 → 0 | no |
| 15 | `L/🧹️normalization/👥️mutation-projection/🟦️.ts` | 51,474 | +0 | 🎮️playground/🧱️stages > 🧱️stages/🏭️handlers > 📡️scan-feed/⚛️react > 🟦️typescript/📇️inventory > 🧹️normalization/🔍️inventory-planning | 8 → 0 | no |
| 16 | `M/📞️directory-client/🟦️.ts` | 51,287 | +0 | 🏪️store/📦️packaging > 🏪️store/📥️installation > 📦️packages/🟦️typescript > 🛍️products/💻️os > 🟦️typescript/📞️directory-client | 8 → 0 | no |
| 17 | `L/🔍️discovery/🧷️rust-path-references/🟦️.ts` | 50,566 | +0 | 📡️scan-feed/⚛️react > 🟦️typescript/📇️inventory > 🧹️normalization/🔍️inventory-planning > 🧹️normalization/🧮️reference-digests > 🧹️normalization/🦀️rust-reference-graph | 8 → 0 | no |
| 18 | `🌎️hub/💡️inference/🧬️schema/🟦️.ts` | 50,536 | +0 | 🍎️substrate/🌱️birth > 🍎️substrate/🌱️birth > 🍎️substrate/🌱️birth > 🛠️dev/🌱️birth > 🚀️local-bootstrap/🏃️execution | 8 → 0 | no |
| 19 | `🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts` | 49,000 | +-194 | 🎛️dashboard/📦️installation > 📦️artifacts/🏗️native-build > 🛠️dev/📸️cut > 🧩️demand/🏭️producer > 🏭️producer/🧱️materialization | 8 → 0 | no |
| 20 | `M/🛂️manifest/📥️mutation-input-schema/🟦️.ts` | 46,713 | +0 | 📸️plan/✅️held > 🏗️build/📋️plan > 🟦️typescript/🎮️playground > L/🎮️playground > 📦️packages/🟦️typescript | 8 → 0 | no |

runtime: 950 files, 7,772,903 bytes leave; of them new since 19 Dec 33,310

## Checks

- Ran in a sandboxed copy: kernels 8/0, closure law 14/0 (see open 1), install preflight 8/0, MCP birth tests as before, 📸️cut tests as before plus `overlay-lease` which was red before and passes now, authorizer test files fail the same names as on unchanged sources.
- Not type-checked (queued).

## Open

1. The closure law is red on live for two computed sites of other work that the table does not declare: `🏃️process/🛫️sealed-start/🟦️.ts` and `🏗️build/🩺️preflight/🔤️names/👷️worker/🟦️.ts`. The 14/0 above had both rows added for the run only.
2. `🚪️entry-law` 2/1, `📥️scope` 1/3, `📦️installed-in-checkout`, `funded-retirement`, `🧊️memo` and `🧪️tests/🟦️.ts` 5/9 are red with the same names without this patch.
3. Still large in every kernel: `🔣️taxonomy.json` (1.4 MB), bazel `🎬️scopes` JSON (416 kB), dependency storage (399 kB), operation catalogue (312 kB), sidecar ready (305 kB).

`bash apply.sh` checks; `bash apply.sh --apply` writes.
