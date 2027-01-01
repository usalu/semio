# Runtime entries: which store each caller uses

By reading, 31 Dec. Paths below `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`. **No stage laid**: callers outside the fixtures would change their store (stop rule).

## Why the store would change outside the fixtures

- `withRepositoryCargoPreparationV1` publishes into the code root today; with its `workspace` it would publish into the caller's repository.
- The two differ in a held `repo exec`: `🏗️build/📜️script.ts:175` replaces `codeRoot` with `held.executionRoot` (the retained runtime snapshot) while the repository stays the checkout; `🏗️build/🔧️tools/🧶️nx/📨️envelope/🟦️.ts:30` hands both on to Nx children.
- There the store would move from the snapshot to the checkout's live store. `🎮️playground/📸️prepared/🟦️.ts:170` already keeps `workspace` and `original.codeRoot` apart.
- A command snapshot (`🏗️build/📥️caller/📤️child/🟦️.ts:60`) sets `workspaceRoot`, `codeRoot` to the same held root: no change there.

## withRepositoryCargoPreparationV1 (store would go from code root to the first argument)

| file:line | today | after | kind | third way (store root field) |
|---|---|---|---|---|
| `⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🧪️tests/🔬️script-commands/🟦️.ts:64` | code root of the invocation | `readNativeCallerAuthorityV1(this.invocation.capabilities).repositoryRoot` | product | as today: the code root |
| `⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🧪️tests/🔬️script-commands/🟦️.ts:75` | code root of the invocation | `readNativeCallerAuthorityV1(this.invocation.capabilities).repositoryRoot` | product | as today: the code root |
| `⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native/🟦️.ts:140` | code root of the invocation | `this.repoRoot` | product | as today: the code root |
| `⚡️caching/🚀️bootstrap/📦️dependencies/🟦️.ts:20` | code root of the invocation | `getWorkspaceRoot(environment)` | product | as today: the code root |
| `🎛️commands/🛠️dev/🎮️playground/📸️prepared/🟦️.ts:170` | code root of the invocation | `workspace` | product | as today: the code root |
| `🎛️commands/🛠️dev/🎮️playground/📸️prepared/🟦️.ts:200` | code root of the invocation | `workspace` | product | as today: the code root |
| `🔍️discovery/🕸️runtime/🔎️verification/💾️storage/🧪️tests/📥️runtime/🟦️.ts:10` | code root of the invocation | `workspace` | test or fixture | as today: the code root |
| `🔍️discovery/🕸️runtime/🔎️verification/💾️storage/🧪️tests/📥️runtime/🟦️.ts:11` | code root of the invocation | `workspace` | test or fixture | as today: the code root |
| `🕸️dependencies/🧭️direction/🦀️cargo/🏃️execution/🟦️.ts:14` | code root of the invocation | `repoRoot` | product | as today: the code root |
| `🗂️workspaces/🦀️cargo/🛠️preparation/🧪️tests/📥️original-control/🟦️.ts:30` | code root of the invocation | `repositoryRoot` | test or fixture | as today: the code root |
| `🗂️workspaces/🦀️cargo/🧪️tests/🧰️runtime/🟦️.ts:46` | code root of the invocation | `repositoryV1.root` | test or fixture | private repository (changes, intended) |

`🛠️preparation/🧪️tests/🔬️script-commands/🟦️.ts` is product code despite its folder: `🛠️preparation/📜️script.ts` imports it.

## withRepositoryCompilerRuntimeEntriesV1 called directly (store unchanged if each says its value twice)

| file:line | store today and after | kind | third way (store root field) |
|---|---|---|---|
| `⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/📥️store/🟦️.ts:30` | `testCheckoutRootV1()` | test or fixture | as today: the code root |
| `⚡️caching/📦️artifacts/💾️storage/🧪️tests/lease-admission.test.ts:74` | `codeRoot` | test or fixture | as today: the code root |
| `⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts:65` | `readNativeCallerAuthorityV1(invocation.capabilities).codeRoot` (changes with Cargo preparation, above) | product | as today: the code root |
| `⚡️caching/🕸️graph/🏁️startup/🚦️service/🟦️.ts:75` | `root` | product | as today: the code root |
| `⚡️caching/🕸️graph/🏁️startup/🚦️service/🧪️tests/👁️outputs/📥️runtime/🟦️.ts:39` | `root` | test or fixture | as today: the code root |
| `⚡️caching/🕸️graph/🏁️startup/🚦️service/🧪️tests/👁️outputs/🧊️provider/🟦️.ts:82` | `root` | test or fixture | as today: the code root |
| `⚡️caching/🕸️graph/🏁️startup/🚦️service/🧪️tests/👁️outputs/🧊️provider/🟦️.ts:87` | `this.root` | test or fixture | as today: the code root |
| `⚡️caching/🚀️bootstrap/📜️script.ts:404` | `this.root` | product | as today: the code root |
| `⚡️caching/🦀️cargo/📦️units/🧪️tests/🔬️script-commands/🟦️.ts:35` | `authority.codeRoot` | test or fixture | as today: the code root |
| `🎛️commands/🚀️release/🟦️.ts:42` | `codeRoot` | product | as today: the code root |
| `🎛️commands/🛠️dev/🌐️browser-site/🏗️run/🟦️.ts:43` | `authority.codeRoot` | product | as today: the code root |
| `🎛️commands/🛠️dev/🌐️browser-site/🟦️.ts:26` | `authority.codeRoot` | product | as today: the code root |
| `🎛️commands/🛠️dev/🌐️browser-site/🟦️.ts:33` | `authority.codeRoot` | product | as today: the code root |
| `🎛️commands/🛠️dev/🌱️birth/🎭️matrix-renderer/📡️transport/🚪️entry.ts:19` | `original.codeRoot` | product | as today: the code root |
| `🎛️commands/🛠️dev/🎮️playground/📸️prepared/📥️entry.ts:18` | `original.codeRoot` | product | as today: the code root |
| `🎛️commands/🛠️dev/🎮️playground/🧱️stages/📜️script.ts:15` | `readNativeCallerAuthorityV1(original.capabilities).codeRoot` | product | as today: the code root |
| `🎛️commands/🛠️dev/🟦️.ts:57` | `original.codeRoot` | product | as today: the code root |
| `🎛️commands/🛠️dev/🟦️.ts:161` | `original.codeRoot` | product | as today: the code root |
| `🎛️commands/🛠️dev/🟦️.ts:199` | `original.codeRoot` | product | as today: the code root |
| `🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/👷️worker.ts:95` | `workerData.root` | product | as today: the code root |
| `🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🧵️process/🛡️overlay/👷️worker.ts:21` | `workerData.root` | product | as today: the code root |
| `🏗️build/🏡️resident/🧪️tests/👷️slice-worker-scope/🟦️.ts:5` | `workerData.root` | test or fixture | as today: the code root |
| `🏗️build/📥️source/🔏️closure/🧪️tests/🚫️cache-root-refusal/🟦️.ts:19` | `testCheckoutRootV1()` | test or fixture | as today: the code root |
| `🔍️discovery/🕸️runtime/🧪️tests/🏗️build-producer/🟦️.ts:88` | `checkout` | test or fixture | as today: the code root |
| `🧪️testing/🌱️genuine-birth/🧫️private-workspace/🟦️.ts:78` | `selected.codeRoot` | test or fixture | as today: the code root |
| `🧪️testing/🧫️private-repository/📥️invocation/🟦️.ts:53` | `testCheckoutRootV1()` | test or fixture | as today: the code root |
| `🧪️testing/🧫️private-repository/🟦️.ts:75` | `testCheckoutRootV1()` | test or fixture | as today: the code root |

`withRepositoryRuntimeEntriesV1` and `withRepositoryReportRuntimeEntriesV1` are outside this change.

## A cut that changes nothing for product callers

- `withRepositoryCargoPreparationV1` publishes into its `workspace` only when the code root is neither that repository nor a retained snapshot of it, else into the code root. The fixtures are the one case of an unrelated code root; the check needs the snapshot receipt (`.snapshot.json` `origin`), as `withHeldRuntimeExecBootstrapV1` reads it.
- Or: decide that a held exec shall publish into the checkout store, and lay the change as asked.

## Every suite that starts a runtime entry with the live checkout as code root (static, 31 Dec)

Searched `git ls-files 🧰️framework/🛍️products/🦑️repo/🔨️modules` (all TypeScript read) and `git grep -l` over `🧰️framework` outside it. Nothing outside `🧰️framework` was searched. Found by imports, not by a run: a listed suite reaches such a call, it need not execute it in every mode.

**The first write is in the test process itself.** `privateRepositoryInvocationV1` passes `testCheckoutRootV1()` to the runtime entry, so `prepare`, `invoke` and the retirement of an owned private repository publish into the live store. That includes the two Cargo suites: their top-level `prepare(...)` comes before any fixture child.

Coverage holds only for the variant where the runtime scope reads the store root from the grant (the record), for all three functions: the private grant is issued for the private root, so its store root is private with no helper change. With a store argument said by each caller instead, `🧪️testing/🧫️private-repository/📥️invocation/🟦️.ts:53` must say the private root as well.

### Covered by the change (194)

- `🧰️framework/🔨️modules/🏃️process/💾️state/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎯️recipe/🧪️tests/hub-final.test.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎯️recipe/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧪️tests/🎭️stub/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/🧪️tests/⚛️atomic-replace/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🧰️framework/🔨️modules/🏃️process/🧪️testing/🦀️cargo/🎯️exact/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🧰️framework/🔨️modules/🖼️canvas/🔌️runtime-assets/🚚️staging/🏗️producer/🧪️tests/managed.test.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/📸️local-site-proof/🧪️tests/graph-integration.test.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️reference/🟦️.integration.test.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🧪️tests/prepared-flow-missing.test.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚖️laws/🧫️test-store-isolation/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🌐️vite/💾️storage/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🌐️vite/📥️inputs/🔬️census/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🌐️vite/📥️inputs/🧪️tests/🔬️readiness/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/📍️layout/🧪️tests/🟦️.test.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📏️capacity/♻️recovery/📦️install-scratch/🧪️tests/owner.test.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📏️capacity/🧪️tests/♻️pressure/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📏️capacity/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests/🕸️units/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🎟️reservation/🧪️tests/🍎️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🧪️tests/📥️phase/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🧪️tests/📥️required/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/⚙️setup/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/🧪️tests/⚓️anchor/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/🧪️tests/🏗️native-build/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/🧪️tests/🧵️prepared-worker/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🧪️tests/degraded-image.test.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🧪️tests/📐️layout/🍎️physical/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧪️tests/🔁️revalidation/🍎️withdrawn-cleanup-recheck/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/degraded-lane.test.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/host-fit.test.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/host-share.test.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/📥️parent/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/🫥️existing-only/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/🏦️funded/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/📥️purpose/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️outputs/🧪️tests/📥️purpose/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`) through `⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️outputs/🧪️tests/📥️purpose/🟦️.ts`
- `⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️outputs/🧪️tests/🗄️persistent-state/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️outputs/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/📦️artifacts/🏗️native-build/📥️published/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/📦️artifacts/💾️storage/🧪️tests/📥️physical/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/📦️artifacts/📋️native-orchestration/🧪️tests/📬️test-body/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/📦️artifacts/🔒️bounded/🧪️tests/🍎️image/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/📦️artifacts/🔒️bounded/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/📦️artifacts/🧪️tests/optional-group.test.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/📦️artifacts/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🕸️graph/🏁️startup/🚦️service/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🕸️graph/🏁️startup/🧬️lifetime/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧹️retirement/🧪️tests/🪢️custody/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🚀️bootstrap/🔌️nx-plugin/📤️arguments/🧪️tests/📥️native-caller/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🚀️bootstrap/🛠️tools/📥️use/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/🎟️capacity/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/📥️source/🔗️derivative/📤️copy/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/📥️source/🔗️derivative/🔏️index/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/📥️source/🔗️derivative/🧪️tests/🛂️sdk-fences/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/📥️source/🔗️derivative/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧪️tests/zz-base03.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧪️tests/📥️data/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧪️tests/🧊️memo/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🚀️bootstrap/🛠️tools/🦀️rustup/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🚀️bootstrap/🛠️tools/🦀️rustup/🧰️adoption/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🚀️bootstrap/🛠️tools/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🚀️bootstrap/🛠️tools/🧹️retention/📏️headroom/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🚀️bootstrap/🛠️tools/🧹️retention/📥️physical/🧪️tests/📥️negative/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🚀️bootstrap/🛠️tools/🧹️retention/📥️physical/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🚀️bootstrap/🛠️tools/🧹️retention/📦️generation/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🦀️cargo/📦️units/🏗️compiler/🔏️code/🧪️tests/📖️reader/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🦀️cargo/📦️units/🧪️tests/📥️source/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🦀️cargo/📦️units/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🧪️tests/🎮️playground-preparation/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`) through `⚡️caching/🧪️tests/⚡️cache-contracts/🧾️command-inputs/🟦️.ts`
- `⚡️caching/🧪️tests/📦️native-dependencies/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🧪️tests/🧊️dashboard-execution/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🧹️pruning/🏪️budget/📜️history/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🧹️pruning/🔒️incremental/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🧹️pruning/🔒️store/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🎛️commands/🛠️dev/🌐️browser-site/🎫️generation/🧪️tests/🎫️direct.test.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🎛️commands/🛠️dev/🌐️browser-site/🎫️generation/🧪️tests/🟦️.test.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏃️process/🦀️cargo/🎯️exact/🧪️tests/🍎️image/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏃️process/🦀️cargo/🧪️testing/📦️executable/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/⌨️command/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/⏳️tools-grace/🧪️tests/🔄️handoff/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🎚️mode/🦀️profile/🧪️tests/⚙️arguments/🎭️roles/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🎚️mode/🦀️profile/🧪️tests/⚙️arguments/📐️context/🦀️rlib-context/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🎚️mode/🦀️profile/🧪️tests/⚙️arguments/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🎚️mode/🦀️profile/🧪️tests/🦀️profile-precedence/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🏃️execution/🧪️tests/🕸️graph-owners/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🏡️resident/🧪️tests/🏗️provision/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/👁️observation/🧪️tests/⚡️incremental/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/👁️observation/🧪️tests/📦️projects/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/👁️observation/🧪️tests/🧱️blocks/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/👁️observation/🧪️tests/🪪️presence/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/📊️reporting/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/📖️storybook/💾️storage/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/📥️caller/🎯️flow-task/🧪️tests/held.test.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/📥️caller/🎯️site-task/🧪️tests/held.test.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/📥️caller/🎯️static-task/🧪️tests/held.test.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/📥️inputs/🎯️selected/📦️snapshot/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/📥️inputs/🎯️selected/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/📥️inputs/💾️storage/🧪️tests/♻️scoped/🔄️lifetime/🍎️nx-recovery-after-maintenance/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/📥️inputs/💾️storage/🧪️tests/♻️scoped/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/📥️inputs/💾️storage/🧪️tests/📒️ledger/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/📥️inputs/💾️storage/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/📥️inputs/💾️storage/🧪️tests/🩹️torn-closure/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/📥️inputs/💾️storage/🧪️tests/🪣️refusal/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/📥️inputs/📂️membership/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/📥️inputs/🔏️revision/🧪️tests/📌️pinned-edits/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/📥️inputs/🔏️revision/🧪️tests/🔒️loaded-image/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/📥️inputs/🔏️revision/🧪️tests/🖼️captured-image/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/📥️inputs/🔏️revision/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/📥️inputs/🔏️revision/🧪️tests/🧊️own-stamp/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/📥️source/🔏️closure/🏗️compiler/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/📥️source/🔏️closure/🧪️tests/🔏️selection/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/📸️snapshot/🪪️producer-grant/🧪️tests/held.test.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🔧️tools/🏗️bazel/🧪️tests/🟦️-orig06.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🔧️tools/🏗️bazel/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🔧️tools/🏗️bazel/🧵️sessions/🧪️tests/🔬️concurrency/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🕸️graph/📥️inference/📦️project-nodes/🌐️owner-pool/🧪️tests/🗃️shared-closures/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🕸️graph/📥️inference/📦️project-nodes/🚧️source-failure/🧪️tests/⏳️replica-unsettled/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🕸️graph/📥️inference/📦️project-nodes/🚧️source-failure/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🕸️graph/📥️inference/📦️project-nodes/🧪️tests/🎯️foreign-owner-stop/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🕸️graph/📥️inference/📦️project-nodes/🧪️tests/📈️inferred/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🕸️graph/📥️inference/📦️project-nodes/🧪️tests/🛟️farm-isolation/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🕸️graph/📥️inference/📦️project-nodes/🧪️tests/🛟️owner-withheld/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🕸️graph/📥️inference/📦️project-nodes/🧪️tests/🦀️cargo-stand-in/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🕸️graph/📥️inference/🧪️tests/♻️owner-reuse/🏭️build.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🕸️graph/📥️inference/🧪️tests/♻️owner-reuse/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🕸️graph/📥️inference/🧪️tests/🎯️target-fanout/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🕸️graph/📥️inference/🧪️tests/💾️durable-entries/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🕸️graph/📥️inference/🧪️tests/🔌️providers/🎯️requested-group/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🕸️graph/📥️inference/🧪️tests/🔌️providers/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🕸️graph/📥️inference/🧪️tests/🔗️late-closures/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🕸️graph/📥️inference/🧪️tests/🚧️withheld-rows/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🕸️graph/📥️inference/🧪️tests/🧮️module-memo/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🕸️graph/📥️inference/🧪️tests/🧮️pass-verdicts/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🕸️graph/📥️inference/🧪️tests/🧰️shared-prime/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🕸️graph/📥️inference/🧪️tests/🧷️closure-facts/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🕸️graph/📥️inference/🧪️tests/🪤️take-no-derive/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🕸️graph/📥️inference/🧪️tests/🪦️stale-take/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🕸️graph/📥️inference/🧪️tests/🪪️layer-ids/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🕸️graph/📥️inference/🧪️tests/🪪️verification-stamps/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🕸️graph/📥️inference/🧪️tests/🫧️flat-heap/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🧪️tests/🔁️answer-validity/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🧪️tests/🧊️global-row-refresh/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🧪️tests/🧱️layer-lost/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🕸️graph/📥️load/💾️owner-checkpoint/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🕸️graph/🦀️rust/📥️intent/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🗓️scheduler/🧪️tests/🛫️single-flight/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🚀️bootstrap/📦️parsers/🧪️tests/📥️resolution/🟦️-orig06.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🚀️bootstrap/📦️parsers/🧪️tests/📥️resolution/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🚀️bootstrap/📦️parsers/🧪️tests/🟦️-orig06.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🚀️bootstrap/📦️parsers/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🧠️memory/🧪️tests/🎫️reservation/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🧪️tests/🏗️native/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🧪️tests/🕸️graph/📌️pinned-publication/🟦️-orig06.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🧪️tests/🕸️graph/📌️pinned-publication/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🧪️tests/🕸️graph/🔌️nx-engine/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🧪️tests/🕸️graph/🧰️support/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🧭️selection/🎯️scope/🧪️tests/🧶️nx/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🧭️selection/📥️closure/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🏗️build/🧹️cache-gc/🧪️tests/🧊️rust-image/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🔍️discovery/🕸️runtime/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🕸️dependencies/🟦️typescript/⚙️configured/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🗂️workspaces/🦀️cargo/🏃️command/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🗂️workspaces/🦀️cargo/🛠️preparation/🔁️replan/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🗂️workspaces/🦀️cargo/🛠️preparation/🧪️tests/🔒️closed-receipt/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🗂️workspaces/🦀️cargo/🛠️preparation/🧪️tests/🔒️workspace-lease/🪢️overlap/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🗂️workspaces/🦀️cargo/🛠️preparation/🧪️tests/🪜️escalation/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🗂️workspaces/🦀️cargo/🧪️tests/🎯️closure-oracle/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`); `cargoPreparationFixtureEnvironmentV1` (`findWorkspaceRoot`)
- `🗂️workspaces/🦀️cargo/🧪️tests/📥️original-control/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🗂️workspaces/🦀️cargo/🧪️tests/🕰️queued-preparation/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`); `cargoPreparationFixtureEnvironmentV1` (`findWorkspaceRoot`)
- `🗂️workspaces/🦀️cargo/🧪️tests/🛰️fixture-children/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`); `cargoPreparationFixtureEnvironmentV1` (`findWorkspaceRoot`)
- `🗂️workspaces/🦀️cargo/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`); `cargoPreparationFixtureEnvironmentV1` (`findWorkspaceRoot`)
- `🗂️workspaces/🦀️cargo/🧪️tests/🪧️selected-closure/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`); `cargoPreparationFixtureEnvironmentV1` (`findWorkspaceRoot`)
- `🧪️testing/🧫️private-repository/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🧪️testing/🧫️private-repository/🧰️adoption/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🖥️server/🎛️coordinator/🏗️builder/💾️storage/🧪️tests/🔌️nx/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🖥️server/🎛️coordinator/🏗️builder/📥️inputs/🔌️nx/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🖥️server/🎛️coordinator/🏗️builder/📥️inputs/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/⚖️comparison-profiles/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`) through `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/🧰️repository-scan/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/🔍️discovery-contract/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`) through `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/🧰️repository-scan/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/🔮️oracle-governance/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`) through `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/🧰️repository-scan/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/🚷️discovery-boundaries/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/🦠️mutation-catalogs/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`) through `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/🧰️repository-scan/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/🧾️artifact-root-source/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)

### Need more than the store root beside the code root (37), not to be changed here

They take the code root and the grant from the live checkout itself, so their store root would be the live checkout too; each needs a private repository grant for the runtime entry.

- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧪️tests/🦀️cargo/🟦️.ts`: direct call with `lawWorkspaceV1`
- `⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🧪️tests/♻️groups/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`); `withPrivateRepositoryBuildTestInvocationV1` / `withQuiet...` (`testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🧪️tests/📁️census/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`); `withPrivateRepositoryBuildTestInvocationV1` / `withQuiet...` (`testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🧪️tests/🔢️batch/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`); `withPrivateRepositoryBuildTestInvocationV1` / `withQuiet...` (`testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🧪️tests/🛟️unknown-leaf/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`); `withPrivateRepositoryBuildTestInvocationV1` / `withQuiet...` (`testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`); `withPrivateRepositoryBuildTestInvocationV1` / `withQuiet...` (`testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/🎛️operation/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`); direct call through `⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/📥️store/🟦️.ts`
- `⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/📥️purpose/📜️script.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`); direct call through `⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/📥️store/🟦️.ts`
- `⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`); direct call through `⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/📥️store/🟦️.ts`
- `⚡️caching/📦️artifacts/💾️storage/🧪️tests/lease-admission.test.ts`: direct call with `codeRoot`
- `⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🧪️tests/🟦️.ts`: direct call through `⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🧪️tests/🔬️script-commands/🟦️.ts`
- `⚡️caching/🕸️graph/🏁️startup/🚦️service/🧪️tests/👁️outputs/🧊️provider/🟦️.ts`: direct call with `root`, `this.root`
- `⚡️caching/🕸️graph/📤️publication/🧪️tests/📦️transaction/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`); `withPrivateRepositoryBuildTestInvocationV1` / `withQuiet...` (`testCheckoutRootV1()`)
- `⚡️caching/🕸️graph/📤️publication/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`); direct call through `⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/📥️store/🟦️.ts`
- `⚡️caching/🕸️graph/🔏️seal/🎯️selection/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`); direct call through `⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/📥️store/🟦️.ts`
- `⚡️caching/🕸️graph/🔏️seal/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`) through `⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/📥️store/🟦️.ts`; direct call through `⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/📥️store/🟦️.ts`
- `⚡️caching/🦀️cargo/📦️units/🏗️compiler/💾️state/🧪️tests/🎟️funding/🟦️.ts`: direct call through `⚡️caching/🦀️cargo/📦️units/🧪️tests/🔬️script-commands/🟦️.ts`
- `⚡️caching/🦀️cargo/📦️units/🏗️compiler/🦀️rustc/📚️dependencies/🧪️tests/🟦️.ts`: direct call through `⚡️caching/🦀️cargo/📦️units/🧪️tests/🔬️script-commands/🟦️.ts`
- `⚡️caching/🦀️cargo/📦️units/📥️inputs/🔏️snapshot/🧪️tests/🟦️.ts`: direct call through `⚡️caching/🦀️cargo/📦️units/🧪️tests/🔬️script-commands/🟦️.ts`
- `⚡️caching/🦀️cargo/📦️units/📥️inputs/🧪️tests/🟦️.ts`: direct call through `⚡️caching/🦀️cargo/📦️units/🧪️tests/🔬️script-commands/🟦️.ts`
- `🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/✅️conformance/🟦️.ts`: direct call through `🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/✅️conformance/📜️script.ts`
- `🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/🎚️capacity/🟦️.ts`: direct call through `🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/🎚️capacity/📜️script.ts`
- `🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/👁️existing/🟦️.ts`: direct call through `🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/👁️existing/📜️script.ts`
- `🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/👓️reader-lifetime/🟦️.ts`: direct call through `🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/👓️reader-lifetime/📜️script.ts`
- `🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/👶️lifecycle/🟦️.ts`: direct call through `🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/👶️lifecycle/📜️script.ts`
- `🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/📁️directory/🟦️.ts`: direct call through `🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/📁️directory/📜️script.ts`
- `🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/📋️artifact-plan/⏱️tools/🟦️.ts`: direct call through `🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/📋️artifact-plan/⏱️tools/📜️script.ts`
- `🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/📋️artifact-plan/🟦️.ts`: direct call through `🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/📋️artifact-plan/📜️script.ts`
- `🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/🔐️entry-schema/🟦️.ts`: direct call
- `🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/🟦️.ts`: direct call through `🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/📜️script.ts`
- `🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/🧹️whole/🟦️.ts`: direct call through `🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/🧹️whole/📜️script.ts`
- `🏗️build/📥️source/🔏️closure/🧪️tests/🚫️cache-root-refusal/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`); direct call with `testCheckoutRootV1()`
- `🔍️discovery/🕸️runtime/🧪️tests/🏗️build-producer/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`); direct call with `checkout`
- `🗂️workspaces/🦀️cargo/🛠️preparation/🧪️tests/📥️original-control/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`); direct call with `repositoryRoot`
- `🧪️testing/🧫️private-repository/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`); direct call with `testCheckoutRootV1()`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🖥️server/🎛️coordinator/🏗️builder/💾️storage/🧪️tests/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`); `withPrivateRepositoryBuildTestInvocationV1` / `withQuiet...` (`testCheckoutRootV1()`)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/📐️test-layout/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`); `withPrivateRepositoryBuildTestInvocationV1` / `withQuiet...` (`testCheckoutRootV1()`)

### Test-side files that start one, with no suite found that imports or names them

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🧪️tests/🆕️fresh-component/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🧰️framework/🛍️products/📓️print/🧪️tests/🎓️thesis/🧫️workspace/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🧪️tests/📥️required/📦️child/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/🧪️tests/🧵️prepared-worker/👷️asset-publication/📜️script.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/🧪️tests/🧵️prepared-worker/👷️graph-purpose/📜️script.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🕸️graph/🏁️startup/🚦️service/🧪️tests/👁️outputs/📥️runtime/🟦️.ts`: direct call
- `⚡️caching/🚀️bootstrap/🛠️tools/🧹️retention/📏️headroom/🧪️tests/📜️script.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🚀️bootstrap/🛠️tools/🧹️retention/📥️physical/🧪️tests/📥️negative/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🚀️bootstrap/🛠️tools/🧹️retention/📥️physical/🧪️tests/📥️workspace/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🧪️tests/🎯️selected-runtime/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🧪️tests/🔁️graph-revision/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🧪️tests/🔒️trunk-lockfile/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🧪️tests/🔬️script-commands/🟦️.ts`: `runPrivateNativeTestProcessV1` (`selected.codeRoot`)
- `⚡️caching/🧪️tests/🦀️cleanup-boundary/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `⚡️caching/🧹️pruning/🏪️budget/📜️history/🧪️tests/📏️recensus/🟦️.ts`: private repository helper (`privateRepositoryWorkspaceV1` / `privateRepositoryInvocationV1`, which passes `testCheckoutRootV1()`)
- `🔍️discovery/🕸️runtime/🔎️verification/💾️storage/🧪️tests/📥️runtime/🟦️.ts`: direct call
- `🗂️workspaces/🦀️cargo/🧪️tests/🧰️runtime/🧒️child/🟦️.ts`: `cargoPreparationFixtureEnvironmentV1` (`findWorkspaceRoot`)
- `🧪️testing/🌱️genuine-birth/🧫️private-workspace/🧪️tests/🚪️owner/🟦️.ts`: `runPrivateNativeTestProcessV1` (`selected.codeRoot`)

### Covered: paths for the strict line

```
🧰️framework/🔨️modules/🏃️process/💾️state/🧪️tests/🟦️.ts
🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎯️recipe/🧪️tests/hub-final.test.ts
🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎯️recipe/🧪️tests/🟦️.ts
🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧪️tests/🎭️stub/🟦️.ts
🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧪️tests/🟦️.ts
🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/🧪️tests/⚛️atomic-replace/🟦️.ts
🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/🧪️tests/🟦️.ts
🧰️framework/🔨️modules/🏃️process/🧪️testing/🦀️cargo/🎯️exact/🧪️tests/🟦️.ts
🧰️framework/🔨️modules/🖼️canvas/🔌️runtime-assets/🚚️staging/🏗️producer/🧪️tests/managed.test.ts
🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/📸️local-site-proof/🧪️tests/graph-integration.test.ts
🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️reference/🟦️.integration.test.ts
🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🧪️tests/prepared-flow-missing.test.ts
🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🧫️test-store-isolation/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/💾️storage/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/📥️inputs/🔬️census/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/📥️inputs/🧪️tests/🔬️readiness/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/📍️layout/🧪️tests/🟦️.test.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📏️capacity/♻️recovery/📦️install-scratch/🧪️tests/owner.test.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📏️capacity/🧪️tests/♻️pressure/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📏️capacity/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests/🕸️units/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🎟️reservation/🧪️tests/🍎️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🧪️tests/📥️phase/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🧪️tests/📥️required/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/⚙️setup/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/🧪️tests/⚓️anchor/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/🧪️tests/🏗️native-build/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/🧪️tests/🧵️prepared-worker/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🧪️tests/degraded-image.test.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🧪️tests/📐️layout/🍎️physical/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧪️tests/🔁️revalidation/🍎️withdrawn-cleanup-recheck/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/degraded-lane.test.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/host-fit.test.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/host-share.test.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/📥️parent/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/🫥️existing-only/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/🏦️funded/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/📥️purpose/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️outputs/🧪️tests/📥️purpose/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️outputs/🧪️tests/🗄️persistent-state/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️outputs/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/📥️published/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/💾️storage/🧪️tests/📥️physical/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/🧪️tests/📬️test-body/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🔒️bounded/🧪️tests/🍎️image/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🔒️bounded/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🧪️tests/optional-group.test.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🕸️graph/🏁️startup/🚦️service/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🕸️graph/🏁️startup/🧬️lifetime/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧹️retirement/🧪️tests/🪢️custody/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🔌️nx-plugin/📤️arguments/🧪️tests/📥️native-caller/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📥️use/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/🎟️capacity/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/📥️source/🔗️derivative/📤️copy/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/📥️source/🔗️derivative/🔏️index/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/📥️source/🔗️derivative/🧪️tests/🛂️sdk-fences/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/📥️source/🔗️derivative/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧪️tests/zz-base03.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧪️tests/📥️data/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧪️tests/🧊️memo/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🦀️rustup/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🦀️rustup/🧰️adoption/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🧹️retention/📏️headroom/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🧹️retention/📥️physical/🧪️tests/📥️negative/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🧹️retention/📥️physical/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🧹️retention/📦️generation/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/📦️units/🏗️compiler/🔏️code/🧪️tests/📖️reader/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/📦️units/🧪️tests/📥️source/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/📦️units/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🧪️tests/🎮️playground-preparation/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🧪️tests/📦️native-dependencies/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🧪️tests/🧊️dashboard-execution/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🧹️pruning/🏪️budget/📜️history/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🧹️pruning/🔒️incremental/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🧹️pruning/🔒️store/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/🎫️generation/🧪️tests/🎫️direct.test.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/🎫️generation/🧪️tests/🟦️.test.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🎯️exact/🧪️tests/🍎️image/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🧪️testing/📦️executable/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/⏳️tools-grace/🧪️tests/🔄️handoff/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧪️tests/⚙️arguments/🎭️roles/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧪️tests/⚙️arguments/📐️context/🦀️rlib-context/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧪️tests/⚙️arguments/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧪️tests/🦀️profile-precedence/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏃️execution/🧪️tests/🕸️graph-owners/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🏗️provision/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/👁️observation/🧪️tests/⚡️incremental/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/👁️observation/🧪️tests/📦️projects/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/👁️observation/🧪️tests/🧱️blocks/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/👁️observation/🧪️tests/🪪️presence/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📊️reporting/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📖️storybook/💾️storage/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🎯️flow-task/🧪️tests/held.test.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🎯️site-task/🧪️tests/held.test.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🎯️static-task/🧪️tests/held.test.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🎯️selected/📦️snapshot/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🎯️selected/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🧪️tests/♻️scoped/🔄️lifetime/🍎️nx-recovery-after-maintenance/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🧪️tests/♻️scoped/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🧪️tests/📒️ledger/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🧪️tests/🩹️torn-closure/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🧪️tests/🪣️refusal/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/📂️membership/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🔏️revision/🧪️tests/📌️pinned-edits/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🔏️revision/🧪️tests/🔒️loaded-image/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🔏️revision/🧪️tests/🖼️captured-image/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🔏️revision/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🔏️revision/🧪️tests/🧊️own-stamp/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🏗️compiler/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🧪️tests/🔏️selection/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🪪️producer-grant/🧪️tests/held.test.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🏗️bazel/🧪️tests/🟦️-orig06.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🏗️bazel/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🏗️bazel/🧵️sessions/🧪️tests/🔬️concurrency/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🌐️owner-pool/🧪️tests/🗃️shared-closures/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🚧️source-failure/🧪️tests/⏳️replica-unsettled/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🚧️source-failure/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🧪️tests/🎯️foreign-owner-stop/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🧪️tests/📈️inferred/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🧪️tests/🛟️farm-isolation/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🧪️tests/🛟️owner-withheld/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🧪️tests/🦀️cargo-stand-in/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/♻️owner-reuse/🏭️build.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/♻️owner-reuse/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🎯️target-fanout/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/💾️durable-entries/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🔌️providers/🎯️requested-group/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🔌️providers/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🔗️late-closures/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🚧️withheld-rows/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🧮️module-memo/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🧮️pass-verdicts/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🧰️shared-prime/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🧷️closure-facts/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🪤️take-no-derive/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🪦️stale-take/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🪪️layer-ids/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🪪️verification-stamps/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🫧️flat-heap/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🧪️tests/🔁️answer-validity/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🧪️tests/🧊️global-row-refresh/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🧪️tests/🧱️layer-lost/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/💾️owner-checkpoint/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🦀️rust/📥️intent/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🧪️tests/🛫️single-flight/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/📦️parsers/🧪️tests/📥️resolution/🟦️-orig06.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/📦️parsers/🧪️tests/📥️resolution/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/📦️parsers/🧪️tests/🟦️-orig06.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/📦️parsers/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧠️memory/🧪️tests/🎫️reservation/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧪️tests/🏗️native/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧪️tests/🕸️graph/📌️pinned-publication/🟦️-orig06.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧪️tests/🕸️graph/📌️pinned-publication/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧪️tests/🕸️graph/🔌️nx-engine/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧪️tests/🕸️graph/🧰️support/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️selection/🎯️scope/🧪️tests/🧶️nx/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️selection/📥️closure/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧪️tests/🧊️rust-image/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🕸️runtime/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🕸️dependencies/🟦️typescript/⚙️configured/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🏃️command/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🔁️replan/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧪️tests/🔒️closed-receipt/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧪️tests/🔒️workspace-lease/🪢️overlap/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧪️tests/🪜️escalation/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🧪️tests/🎯️closure-oracle/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🧪️tests/📥️original-control/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🧪️tests/🕰️queued-preparation/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🧪️tests/🛰️fixture-children/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🧪️tests/🪧️selected-closure/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧫️private-repository/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧫️private-repository/🧰️adoption/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/🖥️server/🎛️coordinator/🏗️builder/💾️storage/🧪️tests/🔌️nx/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/🖥️server/🎛️coordinator/🏗️builder/📥️inputs/🔌️nx/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/🖥️server/🎛️coordinator/🏗️builder/📥️inputs/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/⚖️comparison-profiles/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/🔍️discovery-contract/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/🔮️oracle-governance/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/🚷️discovery-boundaries/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/🦠️mutation-catalogs/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/🧾️artifact-root-source/🟦️.ts
```

### Not covered: paths

```
🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧪️tests/🦀️cargo/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🧪️tests/♻️groups/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🧪️tests/📁️census/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🧪️tests/🔢️batch/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🧪️tests/🛟️unknown-leaf/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/🎛️operation/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/📥️purpose/📜️script.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/💾️storage/🧪️tests/lease-admission.test.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🕸️graph/🏁️startup/🚦️service/🧪️tests/👁️outputs/🧊️provider/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🕸️graph/📤️publication/🧪️tests/📦️transaction/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🕸️graph/📤️publication/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🕸️graph/🔏️seal/🎯️selection/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🕸️graph/🔏️seal/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/📦️units/🏗️compiler/💾️state/🧪️tests/🎟️funding/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/📦️units/🏗️compiler/🦀️rustc/📚️dependencies/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/📦️units/📥️inputs/🔏️snapshot/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/📦️units/📥️inputs/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/✅️conformance/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/🎚️capacity/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/👁️existing/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/👓️reader-lifetime/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/👶️lifecycle/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/📁️directory/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/📋️artifact-plan/⏱️tools/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/📋️artifact-plan/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/🔐️entry-schema/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/🧹️whole/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🧪️tests/🚫️cache-root-refusal/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🕸️runtime/🧪️tests/🏗️build-producer/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧪️tests/📥️original-control/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧫️private-repository/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/🖥️server/🎛️coordinator/🏗️builder/💾️storage/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/📐️test-layout/🟦️.ts
```


## The third way (store root beside the code root): holds, but too wide, no stage

- Trust today: `codeRoot` is checked only by the record's schema (string, 1 to 256 characters, no NUL). No kind, owner or link check, and unlike `originalRoot` not even `resolve(path) === path`. A store root checked the same way reaches nothing a code root does not reach already.
- The record has no default to fall back on: the schemas are closed, so a required field is refused when missing, but every issuer must write it.
- Product files (17): the record's schemas `⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧬️schema/🔣️.json`, `⚡️caching/🚀️bootstrap/🔌️nx-plugin/📤️arguments/🧬️schema/📥️native-caller.json`, `🏗️build/🧬️schema/📥️authoring.json`, `🏗️build/🧬️schema/📥️caller.json`; its types `⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts`, `🏗️build/📥️caller/📋️contract/🟦️.ts`; its issuers `⚡️caching/📦️artifacts/📋️native-orchestration/📥️caller/🟦️.ts`, `⚡️caching/🚀️bootstrap/🔌️nx-plugin/📤️arguments/🟨️.mjs`, `🏗️build/📜️script.ts`, `🏗️build/📥️caller/🟦️.ts`, `🏗️build/📥️caller/🎫️task/🟦️.ts`, `🏗️build/📥️caller/📤️child/🟦️.ts`, `🏗️build/📥️caller/📤️orchestration/🟨️.mjs`, `🏗️build/🔧️tools/🧶️nx/📨️envelope/🟦️.ts`, `🏗️build/🦀️test-rust/📸️retained/👷️worker/🪪️original.ts`, `🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🟦️.ts`; its reader `🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts`.
- Tests besides: `🗂️workspaces/🦀️cargo/🧪️tests/🧰️runtime/🟦️.ts`, the new test, and the record fixtures.
- Open before laying it: direct callers pass their own root (`root`, `this.root`, `workerData.root`); not checked that it always equals the record's code root. The third column above holds for them only if it does, and not for `🧪️testing/🧫️private-repository/📥️invocation/🟦️.ts:53`, which would move to the private repository (intended).
- `invocation/🟦️.ts` documents runtime entries as machine state of the original checkout; preparation publishes them into the code root instead.


## Step 1: do the product callers pass the record's code root? No, several can differ (stopped here)

The record's roots differ in a command snapshot (`🏗️build/📥️caller/📤️child/🟦️.ts:60`: `originalRoot` the checkout, `codeRoot` the held root) and in a held exec (`🏗️build/📜️script.ts:175`: `codeRoot` replaced).

| caller (file:line) | passes | source | verdict |
|---|---|---|---|
| `⚡️caching/💾️storage/🔒️enforcement/🔌️nx/🟦️.ts:95` | `repositoryRoot` | same file: `resolve(callerOriginalRootV1(original.capabilities))` | **original root, can differ** |
| `⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🟦️.ts:144` | `root` | same file:140 `nxGraphReceivedStoreRootV1` -> `callerMachineRootV1` | **original root, can differ** |
| `⚡️caching/🕸️graph/🏁️startup/🟦️.ts:30` | `...repositoryRoot` | read at the call | **repository root, can differ** |
| `⚡️caching/🕸️graph/📤️publication/🟦️.ts:36`, `:59` | `source` | `:59` `callerRepositoryRootV1(original.capabilities)` | **repository root, can differ** |
| `⚡️caching/🕸️graph/🏁️startup/🚦️service/🟦️.ts:75` | `root` | same file `:80`, `:85`, `:162` pass `birth.repositoryRoot` / `deployment.repositoryRoot` | not shown equal |
| `⚡️caching/🚀️bootstrap/📜️script.ts:404` | `this.root` | `:55` `WORKSPACE_ROOT=getWorkspaceRoot()`, not from the record | not shown equal |
| `🏗️build/⌨️command/📥️entry/🪪️original/🟦️.ts:29` | `proof.root` | the captured command proof, not from the record | not shown equal |
| `🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/👷️worker.ts:95` | `workerData.root` | from the launching process | not shown equal |
| `.../👷️slice-pool/🧵️process/🛡️overlay/👷️worker.ts:21` | `workerData.root` | checked by `sameCheckoutRootsV1`, which accepts code root **or** original root | **can differ** |
| `📥️invocation/🛠️preparation/🟦️.ts:65`, `🎛️commands/🚀️release/🟦️.ts:42`, `🌐️browser-site/🏗️run/🟦️.ts:43`, `🌐️browser-site/🟦️.ts:26`, `:33`, `📡️transport/🚪️entry.ts:19`, `📸️prepared/📥️entry.ts:18`, `🧱️stages/📜️script.ts:15`, `🛠️dev/🟦️.ts:57`, `:161`, `:199` | the record's `codeRoot` | read from the invocation's record (`readOwnedBuildInvocationV1`: `🏗️build/📥️caller/🪪️owned/🟦️.ts:21`) | equal |

So the scope cannot take the store from one record field equal to the code root: today different callers use different roots of the same record.

### A cut that keeps every product store

- Callers keep saying the root; only `withRepositoryCompilerRuntimeEntriesV1` takes code root and store root apart. Direct callers say their present value twice.
- Only `🛠️preparation/🟦️.ts:65` reads the new record field (its value equals `codeRoot` for every product issuer; the fixture record says its private repository).
- `🧪️testing/🧫️private-repository/📥️invocation/🟦️.ts:53` says `(testCheckoutRootV1(), root)`: one helper covers the private-repository suites.


## Part A: stage `runtime-entries-name-their-store-stage` (laid, not queued, nothing run)

Sum `20f2fb0d5491340457f1d415b1c1bd0bcb4bbfec0f80ef586774801f96f68ef4`, 34 files (32 changed, 2 new), bases from live, no `after`. No record, no schema. This replaces the cut and the step 1 list above where they differ.

- `withRepositoryCompilerRuntimeEntriesV1(codeRoot, storeRoot, original, control, body)`; the admitted and report functions keep their signature. 17 product call sites say their present value twice (with `💻️os` plugin readmission and `🏢️semio-tech` norms refresh, outside the library). `🧪️testing/🧫️private-repository/📥️invocation/🟦️.ts:53` says `(testCheckoutRootV1(), root)`.
- Law: `…/🔌️runtime/🧪️tests/🗄️store-root/` (two cases over temporary roots: contents, dates, `.tmp`, leases; plus the private helper leasing in its own store and not in the checkout).

### Do these calls cross a process with an older text?

No call crosses a process: they are imports inside one process, and the captured command hands its children the store directory itself (`SEMIO_CONTENTS_DIRECTORY`). One window remains inside a process: callers that import the runtime leaf lazily (`🛠️dev/🟦️.ts`, `🌐️browser-site`, `📡️transport/🚪️entry.ts`, `🚀️release`, the slice worker) and were loaded before the landing would meet the other arity if their lazy import happens after it (or an old leaf already cached meets a new caller). It fails loudly in the control check, never publishes into a wrong store; a restart ends it.

### Not run

No test, no type check (`hub-calm.py` ended 1); every file of the stage parses. Not verified: that a private repository accepts the `implementation` store below its root (budget census, retirement), and that the law's test envelope writes nothing below the checkout under the strict line.

### Covered by part A alone (189 suites, static)

```
🧰️framework/🔨️modules/🏃️process/💾️state/🧪️tests/🟦️.ts
🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎯️recipe/🧪️tests/hub-final.test.ts
🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎯️recipe/🧪️tests/🟦️.ts
🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧪️tests/🎭️stub/🟦️.ts
🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧪️tests/🟦️.ts
🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/🧪️tests/⚛️atomic-replace/🟦️.ts
🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/🧪️tests/🟦️.ts
🧰️framework/🔨️modules/🏃️process/🧪️testing/🦀️cargo/🎯️exact/🧪️tests/🟦️.ts
🧰️framework/🔨️modules/🖼️canvas/🔌️runtime-assets/🚚️staging/🏗️producer/🧪️tests/managed.test.ts
🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/📸️local-site-proof/🧪️tests/graph-integration.test.ts
🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️reference/🟦️.integration.test.ts
🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🧪️tests/prepared-flow-missing.test.ts
🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🧫️test-store-isolation/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/💾️storage/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/📥️inputs/🔬️census/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/📥️inputs/🧪️tests/🔬️readiness/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/📍️layout/🧪️tests/🟦️.test.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📏️capacity/♻️recovery/📦️install-scratch/🧪️tests/owner.test.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📏️capacity/🧪️tests/♻️pressure/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📏️capacity/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests/🕸️units/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🎟️reservation/🧪️tests/🍎️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🧪️tests/📥️phase/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🧪️tests/📥️required/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/⚙️setup/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/🧪️tests/⚓️anchor/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/🧪️tests/🏗️native-build/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/🧪️tests/🧵️prepared-worker/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🧪️tests/degraded-image.test.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🧪️tests/📐️layout/🍎️physical/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧪️tests/🔁️revalidation/🍎️withdrawn-cleanup-recheck/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/degraded-lane.test.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/host-fit.test.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/host-share.test.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/📥️parent/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/🫥️existing-only/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/🏦️funded/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/📥️purpose/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️outputs/🧪️tests/📥️purpose/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️outputs/🧪️tests/🗄️persistent-state/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️outputs/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/📥️published/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/💾️storage/🧪️tests/📥️physical/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/🧪️tests/📬️test-body/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🔒️bounded/🧪️tests/🍎️image/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🔒️bounded/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🧪️tests/optional-group.test.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🕸️graph/🏁️startup/🚦️service/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🕸️graph/🏁️startup/🧬️lifetime/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧹️retirement/🧪️tests/🪢️custody/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🔌️nx-plugin/📤️arguments/🧪️tests/📥️native-caller/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📥️use/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/🎟️capacity/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/📥️source/🔗️derivative/📤️copy/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/📥️source/🔗️derivative/🔏️index/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/📥️source/🔗️derivative/🧪️tests/🛂️sdk-fences/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/📥️source/🔗️derivative/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧪️tests/zz-base03.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧪️tests/📥️data/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧪️tests/🧊️memo/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🦀️rustup/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🦀️rustup/🧰️adoption/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🧹️retention/📏️headroom/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🧹️retention/📥️physical/🧪️tests/📥️negative/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🧹️retention/📥️physical/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🧹️retention/📦️generation/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/📦️units/🏗️compiler/🔏️code/🧪️tests/📖️reader/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/📦️units/🧪️tests/📥️source/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/📦️units/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🧪️tests/🎮️playground-preparation/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🧪️tests/📦️native-dependencies/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🧪️tests/🧊️dashboard-execution/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🧹️pruning/🏪️budget/📜️history/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🧹️pruning/🔒️incremental/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🧹️pruning/🔒️store/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/🎫️generation/🧪️tests/🎫️direct.test.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/🎫️generation/🧪️tests/🟦️.test.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🎯️exact/🧪️tests/🍎️image/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🧪️testing/📦️executable/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/⏳️tools-grace/🧪️tests/🔄️handoff/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧪️tests/⚙️arguments/🎭️roles/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧪️tests/⚙️arguments/📐️context/🦀️rlib-context/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧪️tests/⚙️arguments/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧪️tests/🦀️profile-precedence/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏃️execution/🧪️tests/🕸️graph-owners/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🏗️provision/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/👁️observation/🧪️tests/⚡️incremental/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/👁️observation/🧪️tests/📦️projects/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/👁️observation/🧪️tests/🧱️blocks/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/👁️observation/🧪️tests/🪪️presence/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📊️reporting/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📖️storybook/💾️storage/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🎯️flow-task/🧪️tests/held.test.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🎯️site-task/🧪️tests/held.test.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🎯️static-task/🧪️tests/held.test.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🎯️selected/📦️snapshot/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🎯️selected/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🧪️tests/♻️scoped/🔄️lifetime/🍎️nx-recovery-after-maintenance/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🧪️tests/♻️scoped/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🧪️tests/📒️ledger/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🧪️tests/🩹️torn-closure/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🧪️tests/🪣️refusal/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/📂️membership/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🔏️revision/🧪️tests/📌️pinned-edits/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🔏️revision/🧪️tests/🔒️loaded-image/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🔏️revision/🧪️tests/🖼️captured-image/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🔏️revision/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🔏️revision/🧪️tests/🧊️own-stamp/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🏗️compiler/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🧪️tests/🔏️selection/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🪪️producer-grant/🧪️tests/held.test.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🏗️bazel/🧪️tests/🟦️-orig06.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🏗️bazel/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🏗️bazel/🧵️sessions/🧪️tests/🔬️concurrency/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🌐️owner-pool/🧪️tests/🗃️shared-closures/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🚧️source-failure/🧪️tests/⏳️replica-unsettled/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🚧️source-failure/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🧪️tests/🎯️foreign-owner-stop/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🧪️tests/📈️inferred/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🧪️tests/🛟️farm-isolation/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🧪️tests/🛟️owner-withheld/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🧪️tests/🦀️cargo-stand-in/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/♻️owner-reuse/🏭️build.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/♻️owner-reuse/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🎯️target-fanout/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/💾️durable-entries/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🔌️providers/🎯️requested-group/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🔌️providers/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🔗️late-closures/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🚧️withheld-rows/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🧮️module-memo/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🧮️pass-verdicts/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🧰️shared-prime/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🧷️closure-facts/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🪤️take-no-derive/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🪦️stale-take/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🪪️layer-ids/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🪪️verification-stamps/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🫧️flat-heap/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🧪️tests/🔁️answer-validity/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🧪️tests/🧊️global-row-refresh/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🧪️tests/🧱️layer-lost/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/💾️owner-checkpoint/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🦀️rust/📥️intent/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🧪️tests/🛫️single-flight/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/📦️parsers/🧪️tests/📥️resolution/🟦️-orig06.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/📦️parsers/🧪️tests/📥️resolution/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/📦️parsers/🧪️tests/🟦️-orig06.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/📦️parsers/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧠️memory/🧪️tests/🎫️reservation/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧪️tests/🏗️native/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧪️tests/🕸️graph/📌️pinned-publication/🟦️-orig06.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧪️tests/🕸️graph/📌️pinned-publication/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧪️tests/🕸️graph/🔌️nx-engine/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧪️tests/🕸️graph/🧰️support/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️selection/🎯️scope/🧪️tests/🧶️nx/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️selection/📥️closure/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧪️tests/🧊️rust-image/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🕸️runtime/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🕸️dependencies/🟦️typescript/⚙️configured/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🏃️command/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🔁️replan/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧪️tests/🔒️closed-receipt/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧪️tests/🔒️workspace-lease/🪢️overlap/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧪️tests/🪜️escalation/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🧪️tests/📥️original-control/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧫️private-repository/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧫️private-repository/🧰️adoption/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/🖥️server/🎛️coordinator/🏗️builder/💾️storage/🧪️tests/🔌️nx/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/🖥️server/🎛️coordinator/🏗️builder/📥️inputs/🔌️nx/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/🖥️server/🎛️coordinator/🏗️builder/📥️inputs/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/⚖️comparison-profiles/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/🔍️discovery-contract/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/🔮️oracle-governance/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/🚷️discovery-boundaries/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/🦠️mutation-catalogs/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/🧾️artifact-root-source/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🧪️tests/🗄️store-root/🟦️.ts
```

### Still write through the preparation child (5 suites, both Cargo suites among them)

Their fixture record says the checkout as code root, and `🛠️preparation/🟦️.ts` publishes there until part B.

```
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🧪️tests/🎯️closure-oracle/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🧪️tests/🕰️queued-preparation/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🧪️tests/🛰️fixture-children/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🧪️tests/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🧪️tests/🪧️selected-closure/🟦️.ts
```

## Part B (paper only): the record field for the preparation child

Change: a required field (working name `storeRoot`) in `⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧬️schema/🔣️.json` and the three other record schemas; only `🛠️preparation/🟦️.ts` reads it. The schemas are closed, so both directions can fail: an old record lacks a required field, a new record carries an unknown one for an old reader.

Test to write first, the record being plain data in `SEMIO_SCRIPT_CAPABILITIES`, so no old program has to run:

| file (below `📥️invocation/🛠️preparation/🧪️tests/🗄️record-generations/`) | content |
|---|---|
| `🧫️old-record.json` | a capabilities record captured from live before the change |
| `🧫️old-schema.json` | the invocation schema as it is in live before the change |
| `🧫️new-record.json` | the same record with the field |
| `🔣️.json` | the cases: who wrote, who reads, expected admission or the expected message |
| `🟦️.ts` | the law |

1. Old caller, new store: `old-record` through `readNativeCallerAuthorityV1` and the preparation entry of the new code. Expected: refused, message naming the missing field, nothing published.
2. New caller, old reader: `new-record` against `old-schema`. Expected by the closed schema: refused.
3. Process level for 1: spawn `🛠️preparation/📜️script.ts` with `old-record` in the environment; exit not 0, the message on stderr, the store directory unchanged.
4. What it has to settle: whether any issuer outlives a landing (held `repo exec`, the Nx daemon, resident services, the promoted `repo` beside the source). If one does, the field cannot become required in one step.


## Does a private repository accept a store below its own root, also when retired? Yes (by reading, not run)

Paths below `📚️library/` unless they start with `🔨️modules/`.

- Making and checking: `🧪️testing/🧫️private-repository/📥️invocation/🟦️.ts:36-43` asks for a root below a scratch parent, its own short root, and partitions, control and lease directories inside it. No list of allowed names, no owner or link check below the root.
- Root capability: `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🛂️root-capability/🟦️.ts:35-45` judges the root's place only.
- Retirement: `🧪️testing/🧫️private-repository/🪦️retirement/🟦️.ts:29-31` retires the budget partitions (`.cache/b/*`, which do not hold `.🧬semio/🦑️repo/⚡️cache/implementation`), `:34` removes the root recursively with `force`. A held store lease is a plain file and goes with it; `release()` afterwards is `rmSync(..,{force:true})` (`🏗️build/🏛️sealed/🌳️state/🟦️.ts`, `leaseContentsV1`), so a missing file is no error. `contents/.tmp` is emptied by the rename in `put` and goes with the root; read-only contents need only a writable parent on POSIX. Windows not judged by a run.
- The retiring invocation now publishes into the root it removes; the removal is the last step of its body, so no later load reads from that store.
- No suite closes an owned workspace itself, and a second `close()` (the helper's `afterAll`) would fail on the missing root. The new case therefore checks in a file-level `afterAll` registered after the helper's; that order holds when the file runs alone.
- New sum: `53fddd7b383295da4e53311f6f6af67d02bd33632dd56ce3475899dc832be57a` (only `🗄️store-root/🟦️.ts` changed).
