# Convergence of the repo tool and the framework process module

Scope: review entries under `🧰️framework/🛍️products/🦑️repo/` and `🧰️framework/🔨️modules/🏃️process/`, plus the earlier scope (os, filesystem, tickets, Cargo.lock).

## Method

1. Every tracked file in both roots equals the fleet commit 2dab52f85178 (coordinator reset); the local work was re-applied on top, never the other way round.
2. The local python rename was mapped to the fleet toolchain API: `requireTestPythonV1()` became `requireTestToolV1("python")` in all remaining call sites (50 files in os, filesystem, plugins, async, runtime, tickets), imports de-duplicated.
3. Gate after each batch: `SEMIO_REPO_SEAL=promote repo` (promotes the live tree to the sealed snapshot and names `path:line:col` when it is blocked). `repo capacity status` alone only exercises the previously sealed snapshot and hid an earlier broken file, so it is not a valid gate.
4. Partially applied local features broke the tool (machine-state resolver, checkout-snapshot dependency stage); those batches were restored to the fleet version.
5. Verification limit: the pinned `uv` and python are not provisioned on this host, so every python-backed test fails here regardless of the change (`repo tools setup toolchains` downloads them); only the promote gate and syntax were verified for the ported files.

## Counts (repo + process entries: 263)

- not-ported: 205
- ported: 53
- already-in-fleet: 3
- n/a: 2

Dry run after the work (all roots): conflicts 58, keptLocalRemoteDeleted 0, keptLocalDeletion 0, merged 74, identical 22742

## Ported

- 0036 `P:🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts` :: reapOrphanGrantFilesV1 (orphaned grant sidecar reaping) added to the fleet status reader and called from readGrants; the reapHostAsksV1 call is dropped because 
- 0045 `P:🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts` :: resetHostBlindNoticesV1 added
- 0049 `P:🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🚨️swap-churn/🟦️.test.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0057 `P:🏗️build/🌡️host-capacity/🧪️tests/🌱️growing-holder/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0071 `P:🏗️build/🌡️host-capacity/🧪️tests/🚑️priority/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0072 `P:🏗️build/🌡️host-capacity/🧪️tests/🚦️starvation/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0075 `P:🏗️build/🌡️host-capacity/🧪️tests/🤝️handover/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0086 `P:🏗️build/🌡️host-capacity/🧪️tests/🪟️windows/🟦️.ts` :: uses resetHostBlindNoticesV1 and requires the python oracle
- 0111 `P:📦️artifacts/🏗️native-build/🧩️component-pass/🧵️job-slots/🧪️tests/🔒️attempt/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0116 `P:🧪️testing/👷️workers/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0120 `P:🪪️agent-sessions/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0133 `R:🎛️dashboard/🧪️tests/🧭️authority/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0138 `ing/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0139 `e/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🧪️tests/⏳️in-flight-temporary/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0145 `R:📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/♻️collection/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0146 `R:📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧪️tests/👓️reading/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0147 `R:📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🕓️walk/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0149 `R:📚️library/⚡️caching/🦀️cargo/📦️units/🏗️compiler/💾️state/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0160 `R:📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/♻️auto-reclaim/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0162 `R:📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/📈️fill/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0164 `R:📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🛡️compilers/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0170 `R:📚️library/⚡️caching/🧹️pruning/⏱️measurement/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0171 `R:📚️library/⚡️caching/🧹️pruning/📦️metadata/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0175 `R:📚️library/🏗️build/⏱️profile/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0180 `R:📚️library/🏗️build/🌐️remote-cache/🧠️memory/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0181 `R:📚️library/🏗️build/🌐️remote-cache/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0182 `R:📚️library/🏗️build/🌐️remote-execution/👷️worker/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0184 `R:📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0187 `R:📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0190 `R:📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0212 `R:📚️library/🏗️build/🏡️resident/🧪️tests/🍎️launchd/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0213 `R:📚️library/🏗️build/🏡️resident/🧪️tests/🔖️revision/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0215 `R:📚️library/🏗️build/👁️observation/🧪️tests/🧩️field/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0216 `R:📚️library/🏗️build/📏️incremental/🏎️bench/⏲️latency/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0230 `R:📚️library/🏗️build/📸️snapshot/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0231 `R:📚️library/🏗️build/📸️snapshot/🧪️tests/🦀️root-config/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0236 `R:📚️library/🏗️build/🔬️typecheck/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0249 `R:📚️library/🏗️build/🕸️graph/🧾️registry-reads/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0250 `R:📚️library/🏗️build/🕸️graph/🩹️closure-repair/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0255 `R:📚️library/🏗️build/🗓️scheduler/📈️learn/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0264 `R:📚️library/🏗️build/🚉️land/🎭️stage-run/🔁️change-sync/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0267 `R:📚️library/🏗️build/🚉️land/🏝️live-laws/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0268 `R:📚️library/🏗️build/🚉️land/🧪️tests/♻️overlay-update/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0269 `R:📚️library/🏗️build/🚉️land/🧪️tests/🚫️unanswered-test-file/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0270 `R:📚️library/🏗️build/🚉️land/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0271 `R:📚️library/🏗️build/🚉️land/🪟️overlay/🎰️slots/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0279 `R:📚️library/🏗️build/🧩️units/⌨️command/🚏️plan/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0283 `R:📚️library/🏗️build/🧭️invocation/🧪️tests/🛰️plan/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0288 `R:📚️library/🏗️build/🩺️doctor/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0289 `R:📚️library/🏗️build/🪪️graph-state/📦️project-records/🧪️tests/📮️retry/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0292 `R:🤝️shared-worktree/🔁️replica/🐌️slow-fs/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0293 `R:🤝️shared-worktree/🔁️replica/📣️conflicts/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 
- 0296 `R:🤝️shared-worktree/🔁️replica/🧷️sidecars/🧪️tests/🟦️.ts` :: python oracle required (requireTestToolV1("python") from the fleet toolchain) instead of a silent skip, applied on the fleet version; not runnable on this host 

## Already in the fleet / not applicable

- 0115 `P:📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts` :: already-in-fleet :: every local line is present in the fleet version (or only a python helper rename)
- 0144 `R:📚️library/⚡️caching/🔣️policy.json` :: already-in-fleet :: every local line is present in the fleet version (or only a python helper rename)
- 0245 `R:📚️library/🏗️build/🕸️graph/🕰️generations/🧩️assembly/🟨️.mjs` :: already-in-fleet :: every local line is present in the fleet version (or only a python helper rename)
- 0308 `P:🏗️build/🌡️host-capacity/🧪️tests/🔼️upgrade/🚪️gate/🟦️.ts` :: n/a :: no local file
- 0309 `P:🏗️build/🌡️host-capacity/🧪️tests/🔼️upgrade/🤝️mutual/🟦️.ts` :: n/a :: no local file

## Not ported (local intent kept in `~/semio-offline-backup/review/NNNN/local` and the local-only modules left in the tree)

### repo host-capacity commands: memory-peaks, disk queue and detached progress rely on local-only modules whose integration points the fleet rewrote (51)

- 0044 `P:🏗️build/🌡️host-capacity/📐️estimates/🟦️.ts`
- 0046 `P:🏗️build/🌡️host-capacity/🔮️oracles/🔣️.json`
- 0050 `P:🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🟦️.ts`
- 0051 `P:🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🦺️victims-and-backpressure/🟦️.test.ts`
- 0052 `P:🏗️build/🌡️host-capacity/🛤️lanes/🚪️admission/🟦️.ts`
- 0053 `P:🏗️build/🌡️host-capacity/🛤️lanes/🚪️admission/🧪️tests/🟦️.ts`
- 0054 `P:🏗️build/🌡️host-capacity/🧪️tests/⛓️hold-and-wait/🐍️oracle/🐍️.py`
- 0055 `P:🏗️build/🌡️host-capacity/🧪️tests/🌤️followup/🟦️.ts`
- 0056 `P:🏗️build/🌡️host-capacity/🧪️tests/🌤️followup/🥒️.feature`
- 0058 `P:🏗️build/🌡️host-capacity/🧪️tests/🎚️elastic-reservation/🟦️.ts`
- 0059 `P:🏗️build/🌡️host-capacity/🧪️tests/🏞️broker-spare/🟦️.ts`
- 0060 `P:🏗️build/🌡️host-capacity/🧪️tests/👁️descendants/🟦️.ts`
- 0061 `P:🏗️build/🌡️host-capacity/🧪️tests/👁️observed-tree/🟦️.test.ts`
- 0062 `P:🏗️build/🌡️host-capacity/🧪️tests/💤️idle-grant/🟦️.ts`
- 0063 `P:🏗️build/🌡️host-capacity/🧪️tests/📉️elastic-curve/🟦️.ts`
- 0064 `P:🏗️build/🌡️host-capacity/🧪️tests/📉️plan-decline/🟦️.ts`
- 0065 `P:🏗️build/🌡️host-capacity/🧪️tests/🔑️exclusive-key/🟦️.ts`
- 0066 `P:🏗️build/🌡️host-capacity/🧪️tests/🔼️upgrade/🐍️oracle/🐍️.py`
- 0067 `P:🏗️build/🌡️host-capacity/🧪️tests/🔼️upgrade/🟦️.ts`
- 0068 `P:🏗️build/🌡️host-capacity/🧪️tests/🔼️upgrade/🥒️.feature`
- 0069 `P:🏗️build/🌡️host-capacity/🧪️tests/🔼️upgrade/🧫️fixtures/🔣️.json`
- 0070 `P:🏗️build/🌡️host-capacity/🧪️tests/🚏️idle-reservation/🟦️.ts`
- 0073 `P:🏗️build/🌡️host-capacity/🧪️tests/🚧️head-of-line/🔣️.json`
- 0074 `P:🏗️build/🌡️host-capacity/🧪️tests/🚧️head-of-line/🟦️.ts`
- 0076 `P:🏗️build/🌡️host-capacity/🧪️tests/🧭️liveness/🟦️.ts`
- 0077 `P:🏗️build/🌡️host-capacity/🧪️tests/🧾️blockers/🟦️.ts`
- 0078 `P:🏗️build/🌡️host-capacity/🧪️tests/🧾️blockers/🥒️.feature`
- 0079 `P:🏗️build/🌡️host-capacity/🧪️tests/🧾️blockers/🧫️fixtures/🔣️.json`
- 0080 `P:🏗️build/🌡️host-capacity/🧪️tests/🧿️companion/📦️packages/🦀️rust/Cargo.toml`
- 0081 `P:🏗️build/🌡️host-capacity/🧪️tests/🧿️companion/🦀️.rs`
- 0082 `P:🏗️build/🌡️host-capacity/🧪️tests/🪑️foreign-accounting/🟦️.ts`
- 0083 `P:🏗️build/🌡️host-capacity/🧪️tests/🪑️head-yield/🐍️.py`
- 0084 `P:🏗️build/🌡️host-capacity/🧪️tests/🪑️head-yield/🟦️.ts`
- 0085 `P:🏗️build/🌡️host-capacity/🧪️tests/🪑️head-yield/🧫️fixtures/🔣️.json`
- 0087 `P:🏗️build/🌡️host-capacity/🧪️tests/🪤️foreign-row/🧫️fixtures/🔣️.json`
- 0089 `P:🏗️build/🌡️host-capacity/🩻️system-daemons/🧪️tests/🟦️.ts`
- 0191 `R:📚️library/🏗️build/🌡️host-capacity/⌨️command/📋️status/🦀️.rs`
- 0192 `R:📚️library/🏗️build/🌡️host-capacity/⌨️command/📋️status/🧪️tests/🟦️.ts`
- 0194 `R:📚️library/🏗️build/🌡️host-capacity/⌨️command/🟦️.ts`
- 0195 `R:📚️library/🏗️build/🌡️host-capacity/💽️disk/🟦️.ts`
- 0196 `R:📚️library/🏗️build/🌡️host-capacity/🟦️.ts`
- 0197 `R:📚️library/🏗️build/🌡️host-capacity/🧪️tests/🔁️restart/🔄️graph-yield.test.ts`
- 0198 `R:📚️library/🏗️build/🌡️host-capacity/🧪️tests/🛑️cancellation/👶️scheduler.test.ts`
- 0199 `R:📚️library/🏗️build/🌡️host-capacity/🧪️tests/🛑️cancellation/🗓️scheduler.test.ts`
- 0200 `R:📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🎛️controller/🟦️.ts`
- 0201 `R:📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🔌️real/🟦️.ts`
- 0202 `R:📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🔣️.json`
- 0203 `R:📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts`
- 0204 `R:📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/🐍️oracle/🐍️.py`
- 0205 `R:📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/🟦️.ts`
- 0206 `R:📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/🧫️fixtures/🔣️.json`

### repo build library: local change spans fleet-rewritten logic; not re-applied (38)

- 0174 `R:📚️library/🏗️build/⏱️profile/🟨️.mjs`
- 0176 `R:📚️library/🏗️build/⚙️operations/🔣️catalog.json`
- 0177 `R:📚️library/🏗️build/⚙️operations/🧪️tests/🧫️fixtures/📖️help/🔣️.json`
- 0179 `R:📚️library/🏗️build/🌐️remote-cache/🖥️server/🧪️tests/🟦️.ts`
- 0183 `R:📚️library/🏗️build/🌐️remote-execution/🗓️scheduler/⚖️placement/🗣️standing/🧪️tests/🟦️.ts`
- 0185 `R:📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🧪️tests/🟦️.ts`
- 0186 `R:📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/cad-budget.test.ts`
- 0188 `R:📚️library/🏗️build/🌐️remote-execution/🛰️agent/🟦️.ts`
- 0189 `R:📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests/🗃️store-writer/🟦️.ts`
- 0208 `R:📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs`
- 0209 `R:📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🧹️reap/🟨️.d.mts`
- 0210 `R:📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/🟨️.mjs`
- 0211 `R:📚️library/🏗️build/🏡️resident/🧪️tests/♻️recycle/🟦️.ts`
- 0217 `R:📚️library/🏗️build/📏️incremental/🏎️bench/🔓️open/🧪️tests/🟦️.ts`
- 0218 `R:📚️library/🏗️build/📏️incremental/🏎️bench/🛰️fleet/🧪️tests/🟦️.ts`
- 0219 `R:📚️library/🏗️build/📏️incremental/🏎️bench/🧭️planning/🧪️tests/🟦️.ts`
- 0233 `R:📚️library/🏗️build/🔣️policy.json`
- 0234 `R:📚️library/🏗️build/🔧️tools/🧶️nx/🪵️failure-tail/🧪️tests/🛰️interruption/🟦️.ts`
- 0235 `R:📚️library/🏗️build/🔬️test-file/⌨️command/🦀️.rs`
- 0251 `R:📚️library/🏗️build/🗄️cas/📋️status/🧪️tests/🟦️.ts`
- 0265 `R:📚️library/🏗️build/🚉️land/🎭️stage-run/🔒️lock/🧪️tests/🟦️.ts`
- 0266 `R:📚️library/🏗️build/🚉️land/🎭️stage-run/🦀️cargo/🧪️tests/🟦️.ts`
- 0272 `R:📚️library/🏗️build/🚉️land/🪟️overlay/🔄️refresh/🧪️tests/🟦️.ts`
- 0273 `R:📚️library/🏗️build/🚉️land/🪟️overlay/🟦️.ts`
- 0274 `R:📚️library/🏗️build/🚢️fleet-status/📥️readers/🟦️.ts`
- 0275 `R:📚️library/🏗️build/🚪️door/🟦️.ts`
- 0276 `R:📚️library/🏗️build/🦀️rust-change/🧪️tests/📜️manifest/🟦️.ts`
- 0277 `R:📚️library/🏗️build/🧠️memory/♻️recycle/🟨️.d.mts`
- 0278 `R:📚️library/🏗️build/🧠️memory/♻️recycle/🟨️.mjs`
- 0280 `R:📚️library/🏗️build/🧭️invocation/🏃️run/🟦️.ts`
- 0281 `R:📚️library/🏗️build/🧭️invocation/🗓️schedule/🟦️.ts`
- 0282 `R:📚️library/🏗️build/🧭️invocation/🛰️plan/🟦️.ts`
- 0284 `R:📚️library/🏗️build/🧭️selection/🎯️scope/🧪️tests/🟦️.ts`
- 0285 `R:📚️library/🏗️build/🧷️format-stamps/🟨️.d.mts`
- 0286 `R:📚️library/🏗️build/🧹️cache-gc/⌨️command/🟦️.ts`
- 0287 `R:📚️library/🏗️build/🧹️cache-gc/🛌️idle/🧪️tests/🟦️.ts`
- 0306 `R:📚️library/🏗️build/🩺️doctor/🧪️tests/💾️small-image/🟦️.ts`
- 0307 `R:📚️library/🏗️build/🩺️doctor/🧪️tests/🔎️probes/🟦️.ts`

### native storage journal: local root-relative journal directories span schema, journal, fixed, cleanup and receivers; fleet journal differs, not re-applied (21)

- 0098 `P:📦️artifacts/🏗️native-build/💾️storage/🍎️image/👟️kick/🟦️.ts`
- 0099 `P:📦️artifacts/🏗️native-build/💾️storage/👁️existing/🟦️.ts`
- 0100 `P:📦️artifacts/🏗️native-build/💾️storage/📜️journal/🟦️.ts`
- 0101 `P:📦️artifacts/🏗️native-build/💾️storage/📤️publication/📸️observation/🧪️tests/🟦️.ts`
- 0102 `P:📦️artifacts/🏗️native-build/💾️storage/🟦️.ts`
- 0103 `P:📦️artifacts/🏗️native-build/💾️storage/🧱️fixed/🟦️.ts`
- 0104 `P:📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/♻️retirement/📋️contract/🟦️.ts`
- 0105 `P:📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🟦️.ts`
- 0106 `P:📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/📥️receiver/🧪️tests/📥️release/🟦️.ts`
- 0107 `P:📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🟦️.ts`
- 0114 `P:📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/👟️kick/🟦️.ts`
- 0134 `R:📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts`
- 0135 `R:📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🧰️maintenance/🟦️.ts`
- 0136 `rary/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🔎️scan/🟦️.ts`
- 0137 `caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🧪️tests/♻️lru/🟦️.ts`
- 0140 `R:📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts`
- 0141 `R:📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧩️images/🟦️.ts`
- 0142 `R:📚️library/⚡️caching/💾️storage/🔒️enforcement/🟦️.ts`
- 0220 `R:📚️library/🏗️build/📥️inputs/💾️storage/📒️ledger/🟨️.mjs`
- 0221 `R:📚️library/🏗️build/📥️inputs/💾️storage/🟨️.mjs`
- 0222 `R:📚️library/🏗️build/📥️inputs/💾️storage/🧪️tests/📒️ledger/🟦️.ts`

### repo caching library: local relayout move, lane fit and generation-directory changes span local-only modules and fleet-changed signatures (21)

- 0143 `R:📚️library/⚡️caching/📦️artifacts/🏗️native-build/🟦️.ts`
- 0148 `R:📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🧾️incremental/🧪️tests/🟦️.ts`
- 0150 `R:📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️script.ts`
- 0151 `R:📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🟦️.ts`
- 0153 `R:📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🎯️product/🟦️.ts`
- 0154 `R:📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts`
- 0155 `R:📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts`
- 0156 `R:📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🧪️tests/🟦️.ts`
- 0157 `R:📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/🔐️pool-claims/🟦️.ts`
- 0158 `R:📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/🚦️admission/🟦️.ts`
- 0159 `R:📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/📤️retention/🟦️.ts`
- 0161 `R:📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🏦️headroom/🧪️tests/🟦️.ts`
- 0163 `R:📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🗑️temporaries/🧪️tests/🟦️.ts`
- 0165 `R:📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🟦️.ts`
- 0166 `R:📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🧱️units/🟦️.ts`
- 0167 `R:📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🧱️units/🧪️tests/🟦️.ts`
- 0168 `R:📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🪦️lane-units/🟦️.ts`
- 0169 `R:📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🪦️lane-units/🧪️tests/🟦️.ts`
- 0299 `R:📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🎯️targets/🧪️tests/🟦️.ts`
- 0300 `R:📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🧩️runs/🧪️tests/🟦️.ts`
- 0301 `R:📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🧱️units/🧪️tests/🛡️active-build/🟦️.ts`

### fleet rewrote the touched logic; local change not re-applied (15)

- 0117 `P:🧪️testing/🧰️toolchain/📌️pinned/🧪️tests/🟦️.ts`
- 0118 `P:🧪️testing/🧰️toolchain/🟦️.ts`
- 0119 `P:🧰️tools/🧪️tests/🔎️resolve/🟦️.ts`
- 0132 `R:⌨️cli/🧭️repo-cli/🦀️.rs`
- 0172 `R:📚️library/🎛️commands/🛠️dev/📸️cut/🔗️dependencies/🧪️tests/overlay-child.test.ts`
- 0173 `R:📚️library/🎛️commands/🛠️dev/📸️cut/🪟️overlay/🧪️tests/short.test.ts`
- 0290 `R:📚️library/🧪️testing/🔬️slice-lab/🧊️frozen/🟦️.ts`
- 0291 `R:🚀️launcher/🧪️tests/📌️runtime-pin-contract/🟦️.ts`
- 0294 `R:🤝️shared-worktree/🔁️replica/🚒️edit-health/🧪️tests/🟦️.ts`
- 0295 `R:🤝️shared-worktree/🔁️replica/🧪️tests/🟦️.ts`
- 0297 `P:🧪️testing/🦀️cargo/🧪️tests/🪜️order/🟦️.ts`
- 0302 `R:📚️library/🏃️process/🦀️cargo/🎟️admission/🧪️tests/🪜️order/🟦️.ts`
- 0303 `R:📚️library/🏃️process/🦀️cargo/📥️dependencies/🧪️tests/✍️writer/🟦️.ts`
- 0304 `R:📚️library/🏃️process/🦀️cargo/🚪️launcher/🟦️.ts`
- 0305 `R:📚️library/🏃️process/🦀️cargo/🚪️launcher/🧪️tests/🟦️.ts`

### graph: local owner-recycle and checkpoint logic superseded by the fleet progress checkpoint (10)

- 0237 `R:📚️library/🏗️build/🕸️graph/📥️inference/📍️coordinates/🟨️.d.mts`
- 0238 `R:📚️library/🏗️build/🕸️graph/📥️load/♻️owner-recycle/🟦️.ts`
- 0239 `R:📚️library/🏗️build/🕸️graph/📥️load/♻️owner-recycle/🧪️tests/🟦️.ts`
- 0240 `R:📚️library/🏗️build/🕸️graph/📥️load/🟦️.ts`
- 0241 `R:📚️library/🏗️build/🕸️graph/📥️load/🪪️owner-vouch/🧪️tests/🧊️immutable/🐍️.py`
- 0242 `R:📚️library/🏗️build/🕸️graph/📥️load/🪪️owner-vouch/🧪️tests/🧊️immutable/🔣️.json`
- 0243 `R:📚️library/🏗️build/🕸️graph/📥️load/🪪️owner-vouch/🧪️tests/🧊️immutable/🟦️.ts`
- 0244 `R:📚️library/🏗️build/🕸️graph/🔁retry/🧪️tests/🧬️seal-digest/🟦️.ts`
- 0246 `R:📚️library/🏗️build/🕸️graph/🚪️admission/💰️budget/🧪️tests/🔣️.json`
- 0247 `R:📚️library/🏗️build/🕸️graph/🚪️admission/💰️budget/🧪️tests/🟦️.ts`

### scheduler: door-phase exclusion relies on the local door observer; fleet scheduler differs (10)

- 0252 `R:📚️library/🏗️build/🗓️scheduler/⏱️tick/🦀️.rs`
- 0253 `R:📚️library/🏗️build/🗓️scheduler/🎟️ticket/🟦️.ts`
- 0254 `R:📚️library/🏗️build/🗓️scheduler/💾️store/🟦️.ts`
- 0256 `R:📚️library/🏗️build/🗓️scheduler/📸️snapshot/🦀️.rs`
- 0257 `R:📚️library/🏗️build/🗓️scheduler/🔒️writer/🦀️.rs`
- 0258 `R:📚️library/🏗️build/🗓️scheduler/🟦️.ts`
- 0259 `R:📚️library/🏗️build/🗓️scheduler/🧪️tests/⏱️tick/🦀️.rs`
- 0260 `R:📚️library/🏗️build/🗓️scheduler/🧪️tests/🐍️.py`
- 0261 `R:📚️library/🏗️build/🗓️scheduler/🧪️tests/🟦️.ts`
- 0262 `R:📚️library/🏗️build/🗓️scheduler/🧪️tests/🧫️fixtures/🔣️.json`

### host-capacity schema: follows the decision core; local backfill horizon keys not re-applied (9)

- 0088 `P:🏗️build/🌡️host-capacity/🧬️schema/🔣️.json`
- 0108 `P:📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🧬️schema/🔣️.json`
- 0152 `R:📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json`
- 0178 `R:📚️library/🏗️build/⚙️operations/🧬️schema/🔣️.json`
- 0193 `R:📚️library/🏗️build/🌡️host-capacity/⌨️command/📋️status/🧬️schema/🔣️.json`
- 0207 `R:📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧬️schema/🔣️.json`
- 0214 `R:📚️library/🏗️build/👁️observation/📥️reuse/🧬️schema/🔣️.json`
- 0248 `R:📚️library/🏗️build/🕸️graph/🚪️admission/💰️budget/🧬️schema/🔣️.json`
- 0263 `R:📚️library/🏗️build/🗓️scheduler/🧬️schema/🔣️.json`

### snapshot: local graph-identity, stale and lane-roots modules wire into advance and snapshot files the fleet rewrote (8)

- 0223 `R:📚️library/🏗️build/📸️snapshot/⏩️advance/🟦️.ts`
- 0224 `R:📚️library/🏗️build/📸️snapshot/⏩️advance/🧪️tests/🟦️.ts`
- 0225 `R:📚️library/🏗️build/📸️snapshot/📈️progress/🧪️tests/🟦️.ts`
- 0226 `R:📚️library/🏗️build/📸️snapshot/📌️read/🟦️.ts`
- 0227 `R:📚️library/🏗️build/📸️snapshot/🗜️packed-table/🧪️tests/🟦️.ts`
- 0228 `R:📚️library/🏗️build/📸️snapshot/🚪️door/🟦️.ts`
- 0229 `R:📚️library/🏗️build/📸️snapshot/🟦️.ts`
- 0232 `R:📚️library/🏗️build/📸️snapshot/🧭️closure/🧪️tests/🟦️.ts`

### host-capacity decision core: fleet implemented its own EASY backfill, traces and install budgets in TS and Rust; local backfill horizon and settled-observed charge floor are a competing design, not re-applied (5)

- 0039 `P:🏗️build/🌡️host-capacity/📏️decision/🎫️queue/🦀️.rs`
- 0040 `P:🏗️build/🌡️host-capacity/📏️decision/💳️charge/🦀️.rs`
- 0041 `P:🏗️build/🌡️host-capacity/📏️decision/🟦️.ts`
- 0042 `P:🏗️build/🌡️host-capacity/📏️decision/🦀️.rs`
- 0043 `P:🏗️build/🌡️host-capacity/📏️decision/🧪️tests/native-cases.json`

### native artifacts: fleet rewrote the touched logic; local change not re-applied (4)

- 0095 `P:📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts`
- 0096 `P:📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🔁️overhead-livelock/🔣️.json`
- 0097 `P:📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🔁️overhead-livelock/🟦️.ts`
- 0113 `P:📦️artifacts/💾️cache/🧹️retirement/🧪️tests/🟦️.ts`

### host-capacity gate: fleet reworked the gate (trace, stage waiters, handover); local door observer / backfilled wait text / orphan reaping rely on the superseded backfill-horizon design (3)

- 0035 `P:🏗️build/🌡️host-capacity/🎫️gate/📋️contract/🟦️.ts`
- 0037 `P:🏗️build/🌡️host-capacity/🎫️gate/📖️status/🦀️.rs`
- 0038 `P:🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts`

### checkout snapshot: local dependency-binding stage needs the local protocol schema keys; fleet protocol differs (3)

- 0092 `P:🏗️build/📸️checkout-snapshot/🟦️.ts`
- 0093 `P:🏗️build/📸️checkout-snapshot/🧪️tests/scoped-hold.test.ts`
- 0094 `P:🏗️build/📸️checkout-snapshot/🧪️tests/🟦️.ts`

### host asks: the fleet already reaps dead or stale asks inside the reader (2)

- 0047 `P:🏗️build/🌡️host-capacity/🙋️asks/🟦️.ts`
- 0048 `P:🏗️build/🌡️host-capacity/🙋️asks/🧪️tests/🟦️.ts`

### machine-state resolver: fleet reworked machinePathV1 (shared roots, image mount guard); local .mjs resolver split conflicts (2)

- 0090 `P:🏗️build/🏠️machine-state/🟦️.ts`
- 0091 `P:🏗️build/🏠️machine-state/🧪️tests/🔒️spelling/🟦️.ts`

### component-pass: local unit footprints and warden retry depend on local-only modules (2)

- 0109 `P:📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts`
- 0110 `P:📦️artifacts/🏗️native-build/🧩️component-pass/🧪️tests/🎚️history/🟦️.ts`

### retained-origin inspection: signature differs from fleet callers (1)

- 0112 `P:📦️artifacts/🏗️native-build/🧾️receipt/📦️retention/📥️reading/🟦️.ts`

## Unresolved and follow-ups

- Local-only modules still sit in the tree without wiring into the fleet files (disk-reservations, memory-peaks, horizon, native image generation, relayout move and leftovers, lane placement and fit, cargo launcher capacity refusal and request inspection, runs and `--detach`, graph-identity, stale, lane-roots, owner-recycle and sibling checkpoints). Each is a self-contained feature whose integration points the fleet rewrote; port them one feature at a time with their own tests (all need `repo tools setup toolchains` first).
- The backfill horizon, settled-observed charge floor, door observer and quiet-upgrade/follow-up/blockers adapters are the largest items; the fleet implemented its own EASY backfill and decision traces in `host-capacity/decision`, so the local design must be re-based on those, not re-applied.
- Ticket artifacts, Cargo.lock and the os and filesystem entries keep the results of the first convergence pass (see res-A to res-J in the session scratchpad); only their python rename was adapted to the fleet API.
