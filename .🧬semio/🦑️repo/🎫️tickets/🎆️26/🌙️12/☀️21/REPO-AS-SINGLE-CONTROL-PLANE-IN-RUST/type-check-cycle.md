# 🔁️ The import cycle behind the heavy type checks

Measured 2026-12-23 on the static imports and lazy `import()` calls (`ts.preProcessFile`), from the files changed that day. `F` = `🧰️framework`, `P` = `🔨️modules/🏃️process`; `🔨️modules/`, `🛍️products/` and a final `/🟦️.ts` are left out of paths.

## Finding

- One strongly connected component of **379 files (7.3 MB), 1121 internal imports**. The next largest are 46 and 20 files.
- Whatever reaches it loads about **3,850 files / 38 MB** (caller/child: 3843 files, 38.4 MB). Such a type check peaks above 1.75–3.7 GB; a check that does not reach it stays at 7–11 MB of source and passes.
- A lazy `import()` does not help: `tsc` follows it.

## Which edges would break it

**No set of 3 to 5 edges breaks it.** The minimum cuts (max-flow) between its three parts:

| From → to | Direct imports | Minimum cut |
| --- | --- | --- |
| `⚡️caching` (122) → `🏗️build` (113) | 15 | 25 |
| `🏗️build` → `⚡️caching` | 40 | 51 |
| rest (144) → `🏗️build` | 19 | 28 |
| `🏗️build` → rest | 21 | 41 |
| `⚡️caching` → rest | 78 | 83 |
| rest → `⚡️caching` | 68 | 79 |

The best five edges found (greedy with exchange steps, so a good set, not a proven optimum) shrink the cycle from 379 to 178 files and the closure of caller/child only from 38.4 to 34.6 MB:

1. `⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🎟️mcp.ts` → `🎛️commands/🛠️dev/🌱️birth` (largest cycle afterwards: 291)
2. `🏗️build/🌐️remote-execution/🚢️status` → `🏗️build/🌐️remote-execution/🛰️sidecar/🎛️runtime` (largest cycle afterwards: 247)
3. `P/📦️artifacts/🏗️native-build/🎟️admission/🌱️growth-port` → `🏗️build/🌡️host-capacity` (largest cycle afterwards: 222)
4. `🏗️build/🚀️bootstrap` → `🏗️build/🌡️host-capacity` (largest cycle afterwards: 197)
5. `🎛️commands/🛠️dev/📸️cut` → `🎛️commands/🛠️dev/🎮️playground/🧩️demand/🏭️producer` (largest cycle afterwards: 178)

Paths without `F/` or `P/` are below `F/🦑️repo/📚️library/`. Carried on, the largest cycle reaches 25 files after **13** edges; the biggest steps are number 7 (`🏗️build/🌡️host-capacity` → `⚡️caching/🚀️bootstrap/🎛️dashboard/📦️installation`, 160 → 120) and number 10 (`🎛️commands/🛠️dev/📸️cut` → `💻️os/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🔏️retained-browser`, 98 → 43). Cycle size is not load size: the 3,400 files outside the cycle stay reachable until the edges into them are cut too.

## Proposal (after the install)

1. Set a direction: `🏗️build` may import `⚡️caching`, never the reverse (at least 25 imports to move).
2. `⌨️command` and `🎛️commands` import the libraries, never the reverse.
3. Add a law that refuses a new cycle, with today's component as the shrinking allowance.

## Members

### `F/🦑️repo/📚️library/⚡️caching` (122)

- `F/🦑️repo/📚️library/⚡️caching/🌐️vite`
- `F/🦑️repo/📚️library/⚡️caching/🌐️vite/🌐️service`
- `F/🦑️repo/📚️library/⚡️caching/🌐️vite/🏗️build`
- `F/🦑️repo/📚️library/⚡️caching/🌐️vite/💾️storage`
- `F/🦑️repo/📚️library/⚡️caching/🌐️vite/📥️inputs`
- `F/🦑️repo/📚️library/⚡️caching/🌐️vite/📥️inputs/🏭️producers`
- `F/🦑️repo/📚️library/⚡️caching/🌐️vite/📥️inputs/📸️capture`
- `F/🦑️repo/📚️library/⚡️caching/🌐️vite/📥️inputs/🔬️census`
- `F/🦑️repo/📚️library/⚡️caching/🌐️vite/🕸️wasm`
- `F/🦑️repo/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler`
- `F/🦑️repo/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth`
- `F/🦑️repo/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/♻️retire/⚓️funded.ts`
- `F/🦑️repo/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/♻️retire/🔄️rebirth/⚙️ports.ts`
- `F/🦑️repo/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🎛️owner.ts`
- `F/🦑️repo/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🎟️authority.ts`
- `F/🦑️repo/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🎟️mcp.ts`
- `F/🦑️repo/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🏪️parent.ts`
- `F/🦑️repo/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🔗️attach`
- `F/🦑️repo/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🛠️setup.ts`
- `F/🦑️repo/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📍️placement`
- `F/🦑️repo/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📏️capacity/♻️recovery`
- `F/🦑️repo/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🚪️ingress/⚙️configuration`
- `F/🦑️repo/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🚪️ingress/⚙️configuration/👓️reading`
- `F/🦑️repo/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🚪️ingress/📥️arguments`
- `F/🦑️repo/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🛠️native-compiler/🪟️windows`
- `F/🦑️repo/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🛤️lane`
- `F/🦑️repo/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store`
- `F/🦑️repo/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication`
- `F/🦑️repo/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/⚙️setup/💰️funding`
- `F/🦑️repo/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/📸️observation`
- `F/🦑️repo/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🧹️headroom`
- `F/🦑️repo/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph`
- `F/🦑️repo/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom`
- `F/🦑️repo/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures`
- `F/🦑️repo/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx`
- `F/🦑️repo/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph`
- `F/🦑️repo/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/🛤️lane`
- `F/🦑️repo/📚️library/⚡️caching/💾️storage/🔒️enforcement/🛠️tools`
- `F/🦑️repo/📚️library/⚡️caching/💾️storage/🔒️enforcement/🛠️tools/🐹️go`
- `F/🦑️repo/📚️library/⚡️caching/📦️artifacts`
- `F/🦑️repo/📚️library/⚡️caching/📦️artifacts/🏗️native-build`
- `F/🦑️repo/📚️library/⚡️caching/📦️artifacts/🏗️native-build/⏱️observation`
- `F/🦑️repo/📚️library/⚡️caching/📦️artifacts/🏗️native-build/📥️published`
- `F/🦑️repo/📚️library/⚡️caching/📦️artifacts/🏗️native-build/📥️published/🔎️receipt`
- `F/🦑️repo/📚️library/⚡️caching/📦️artifacts/👓️reading`
- `F/🦑️repo/📚️library/⚡️caching/📦️artifacts/👓️reading/📚️group`
- `F/🦑️repo/📚️library/⚡️caching/📦️artifacts/💾️storage`
- `F/🦑️repo/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration`
- `F/🦑️repo/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/🌱️environment`
- `F/🦑️repo/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation`
- `F/🦑️repo/📚️library/⚡️caching/📦️artifacts/📌️executable`
- `F/🦑️repo/📚️library/⚡️caching/📦️artifacts/🟦️typescript`
- `F/🦑️repo/📚️library/⚡️caching/📦️artifacts/🟦️typescript/🔗️binding`
- `F/🦑️repo/📚️library/⚡️caching/📦️bundle`
- `F/🦑️repo/📚️library/⚡️caching/🕸️graph/🏁️startup/🚏️admission`
- `F/🦑️repo/📚️library/⚡️caching/🕸️graph/🔏️seal`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/🎛️dashboard/📦️installation`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/📜️script.ts`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/📥️admission/💾️storage`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/♻️collection`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native/🐍️python.ts`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/📥️read-context`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧹️retirement/📄️generation`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/📣️publication`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🚦️concurrent`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🚦️concurrent/💾️storage`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🧭️ownership`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🧭️ownership/🧾️frontier`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🧷️named`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🧷️standing`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🧾️generation`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🧾️generation/💾️storage`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🧾️incremental`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🧾️incremental/💾️storage`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🩹️pointer-repair`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🪞️adopt`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🪞️adopt/💾️storage`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🪴️image-growth`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🪴️image-growth/🌿️storage`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🪴️image-growth/📣️report`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/🛠️tools`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/⚙️operations`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🏗️bazel/📜️script.ts`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🏗️bazel/🩺️readiness`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📥️use`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/🎟️capacity/📥️physical`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/🎟️capacity/🧾️sealed-plan`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/📥️snapshot`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/📥️source/🔗️derivative`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/📥️source/🔗️derivative/📋️projection`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/📥️source/🔗️derivative/📤️copy`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/📥️source/🔗️derivative/📥️reader`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/📥️source/🔗️derivative/🔏️index`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/📥️source/🔗️derivative/🔏️index/📂️tree`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/📥️source/🧊️pristine`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/📥️source/🧳️supply`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/🧊️binary/📥️publication`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/🧊️binary/🔎️verification`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔐️consent`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🕸️wasm`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🟦️bun`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🦀️rustup/📥️bootstrap`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🦀️rustup/📥️capture`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🦀️rustup/📥️installation`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🦀️rustup/📥️installation/🔤️toml`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🦀️rustup/📥️installation/🪪️identity`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🧰️native/🔌️port`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🧹️retention/📥️physical`
- `F/🦑️repo/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🧹️retention/📦️generation`
- `F/🦑️repo/📚️library/⚡️caching/🦀️cargo`
- `F/🦑️repo/📚️library/⚡️caching/🦀️cargo/📦️units/🏗️compiler`
- `F/🦑️repo/📚️library/⚡️caching/🦀️cargo/📦️units/🏗️compiler/💾️state`
- `F/🦑️repo/📚️library/⚡️caching/🦀️cargo/📦️units/🏗️compiler/🔏️code`
- `F/🦑️repo/📚️library/⚡️caching/🦀️cargo/📦️units/🏗️compiler/🔏️code/📖️read`
- `F/🦑️repo/📚️library/⚡️caching/🦀️cargo/📦️units/🏗️compiler/🦀️rustc`
- `F/🦑️repo/📚️library/⚡️caching/🦀️cargo/📦️units/📥️descriptor/🎯️selection`
- `F/🦑️repo/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🧱️component`
- `F/🦑️repo/📚️library/⚡️caching/🧹️pruning/🏪️budget/⚙️execution`
- `F/🦑️repo/📚️library/⚡️caching/🧹️pruning/🏪️budget/📜️history`

### `F/🦑️repo/📚️library/🏗️build` (113)

- `F/🦑️repo/📚️library/🏗️build/⚙️operations/🗓️exec-plan`
- `F/🦑️repo/📚️library/🏗️build/🌐️remote-execution/👷️worker`
- `F/🦑️repo/📚️library/🏗️build/🌐️remote-execution/🖥️server`
- `F/🦑️repo/📚️library/🏗️build/🌐️remote-execution/🗓️scheduler`
- `F/🦑️repo/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/👷️worker`
- `F/🦑️repo/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client`
- `F/🦑️repo/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica`
- `F/🦑️repo/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/👷️worker`
- `F/🦑️repo/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧲️adopt`
- `F/🦑️repo/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧾️native-source/🎯️selection`
- `F/🦑️repo/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧾️native-source/🎯️selection/🧵️.ts`
- `F/🦑️repo/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧾️process-matrix/👷️run`
- `F/🦑️repo/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧾️process-matrix/🚦️readiness/🏠️local.ts`
- `F/🦑️repo/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🧰️command/🛠️worker-tools`
- `F/🦑️repo/📚️library/🏗️build/🌐️remote-execution/🚢️status`
- `F/🦑️repo/📚️library/🏗️build/🌐️remote-execution/🛰️agent`
- `F/🦑️repo/📚️library/🏗️build/🌐️remote-execution/🛰️agent/🎟️lease`
- `F/🦑️repo/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🎛️runtime`
- `F/🦑️repo/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🏊️pool`
- `F/🦑️repo/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🏥️health`
- `F/🦑️repo/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/👷️agent`
- `F/🦑️repo/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🕸️graph`
- `F/🦑️repo/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🕸️graph/📥️adoption`
- `F/🦑️repo/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🗄️cache`
- `F/🦑️repo/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🗓️scheduler`
- `F/🦑️repo/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready`
- `F/🦑️repo/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🩹️green-heal/🔌️real`
- `F/🦑️repo/📚️library/🏗️build/🌡️host-capacity`
- `F/🦑️repo/📚️library/🏗️build/🌡️host-capacity/🔍️cargo-inspection/🛂️admission`
- `F/🦑️repo/📚️library/🏗️build/🌡️host-capacity/🚏️marks`
- `F/🦑️repo/📚️library/🏗️build/🏥️compile-health/⌨️command`
- `F/🦑️repo/📚️library/🏗️build/🏥️compile-health/🏃️round`
- `F/🦑️repo/📚️library/🏗️build/💥️broken/🏃️sweep`
- `F/🦑️repo/📚️library/🏗️build/📊️reporting`
- `F/🦑️repo/📚️library/🏗️build/📖️storybook/🧰️preparation/🕸️engines`
- `F/🦑️repo/📚️library/🏗️build/📥️caller`
- `F/🦑️repo/📚️library/🏗️build/📥️caller/🎫️task`
- `F/🦑️repo/📚️library/🏗️build/📥️caller/📤️child`
- `F/🦑️repo/📚️library/🏗️build/📥️inputs/🎯️selected/📦️snapshot`
- `F/🦑️repo/📚️library/🏗️build/📥️inputs/🎯️selected/🦀️rust`
- `F/🦑️repo/📚️library/🏗️build/📥️inputs/💾️storage/📒️ledger/🟨️.d.mts`
- `F/🦑️repo/📚️library/🏗️build/📥️inputs/💾️storage/🔧️custody/🟨️.d.mts`
- `F/🦑️repo/📚️library/🏗️build/📥️inputs/💾️storage/🟨️.d.mts`
- `F/🦑️repo/📚️library/🏗️build/📥️inputs/🟨️.d.mts`
- `F/🦑️repo/📚️library/🏗️build/📸️snapshot`
- `F/🦑️repo/📚️library/🏗️build/📸️snapshot/⏩️advance`
- `F/🦑️repo/📚️library/🏗️build/📸️snapshot/📌️read`
- `F/🦑️repo/📚️library/🏗️build/📸️snapshot/🔁️reuse`
- `F/🦑️repo/📚️library/🏗️build/📸️snapshot/🥂️bless`
- `F/🦑️repo/📚️library/🏗️build/📸️snapshot/🧊️frozen`
- `F/🦑️repo/📚️library/🏗️build/📸️snapshot/🧊️frozen/📋️used`
- `F/🦑️repo/📚️library/🏗️build/📸️snapshot/🪪️go-grant`
- `F/🦑️repo/📚️library/🏗️build/🔬️test-file`
- `F/🦑️repo/📚️library/🏗️build/🔬️test-file/🛂️capacity`
- `F/🦑️repo/📚️library/🏗️build/🔬️test-file/🧪️vitest/📍️declarations`
- `F/🦑️repo/📚️library/🏗️build/🔬️test-file/🧭️runner`
- `F/🦑️repo/📚️library/🏗️build/🔬️test-file/🧰️needs`
- `F/🦑️repo/📚️library/🏗️build/🕸️graph`
- `F/🦑️repo/📚️library/🏗️build/🕸️graph/📁️workspace`
- `F/🦑️repo/📚️library/🏗️build/🕸️graph/📌️retained`
- `F/🦑️repo/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🏊️project-farm/🟨️.d.mts`
- `F/🦑️repo/📚️library/🏗️build/🕸️graph/📥️inference/🔎️owner-discovery/🟨️.d.mts`
- `F/🦑️repo/📚️library/🏗️build/🕸️graph/📥️inference/🛡️policy/🟨️.d.mts`
- `F/🦑️repo/📚️library/🏗️build/🕸️graph/📥️inference/🟨️.d.mts`
- `F/🦑️repo/📚️library/🏗️build/🕸️graph/📥️load`
- `F/🦑️repo/📚️library/🏗️build/🕸️graph/📥️load/♻️pass-reuse`
- `F/🦑️repo/📚️library/🏗️build/🕸️graph/📥️load/🌱️sibling-seed`
- `F/🦑️repo/📚️library/🏗️build/🕸️graph/📥️load/🎯️moved-scope`
- `F/🦑️repo/📚️library/🏗️build/🕸️graph/📥️load/🔄️sibling-reseed`
- `F/🦑️repo/📚️library/🏗️build/🕸️graph/📥️load/🧭️registry-follow`
- `F/🦑️repo/📚️library/🏗️build/🕸️graph/📥️load/🪦️forgotten-paths`
- `F/🦑️repo/📚️library/🏗️build/🕸️graph/🔍️projection/👓️reader`
- `F/🦑️repo/📚️library/🏗️build/🕸️graph/🔍️projection/📡️worker`
- `F/🦑️repo/📚️library/🏗️build/🕸️graph/🔎️queries`
- `F/🦑️repo/📚️library/🏗️build/🕸️graph/🕊️release`
- `F/🦑️repo/📚️library/🏗️build/🕸️graph/🕰️host`
- `F/🦑️repo/📚️library/🏗️build/🕸️graph/🛑️custody`
- `F/🦑️repo/📚️library/🏗️build/🕸️graph/🛑️custody/reset-plan.ts`
- `F/🦑️repo/📚️library/🏗️build/🕸️graph/🤝️prefetch`
- `F/🦑️repo/📚️library/🏗️build/🕸️graph/🦀️rust`
- `F/🦑️repo/📚️library/🏗️build/🕸️graph/🦀️rust/📥️intent/🏃️routing`
- `F/🦑️repo/📚️library/🏗️build/🕸️graph/🧭️discovery`
- `F/🦑️repo/📚️library/🏗️build/🕸️graph/🪪️read-identity`
- `F/🦑️repo/📚️library/🏗️build/🚀️bootstrap`
- `F/🦑️repo/📚️library/🏗️build/🚉️land/🎭️stage-run/🔒️lock/🫧️owners`
- `F/🦑️repo/📚️library/🏗️build/🚉️land/👷️remote-worker`
- `F/🦑️repo/📚️library/🏗️build/🚢️fleet-status/📥️readers`
- `F/🦑️repo/📚️library/🏗️build/🚧️limits`
- `F/🦑️repo/📚️library/🏗️build/🚧️limits/👁️watch`
- `F/🦑️repo/📚️library/🏗️build/🚧️limits/👷️worker-class`
- `F/🦑️repo/📚️library/🏗️build/🚧️limits/🔮️predict`
- `F/🦑️repo/📚️library/🏗️build/🦀️rust-change/🌬️fanout`
- `F/🦑️repo/📚️library/🏗️build/🦀️rust-change/🚦️gate`
- `F/🦑️repo/📚️library/🏗️build/🦀️test-rust/📸️retained/👷️worker/🎛️run.ts`
- `F/🦑️repo/📚️library/🏗️build/🦀️test-rust/📸️retained/👷️worker/📤️complete.ts`
- `F/🦑️repo/📚️library/🏗️build/🦀️test-rust/📸️retained/👷️worker/🪪️original.ts`
- `F/🦑️repo/📚️library/🏗️build/🦀️test-rust/📸️retained/🚚️transport/👷️worker.ts`
- `F/🦑️repo/📚️library/🏗️build/🦀️test-rust/📸️retained/🚚️transport/🚦️qualification`
- `F/🦑️repo/📚️library/🏗️build/🦀️test-rust/📸️retained/🧾️receipt/💾️authority.ts`
- `F/🦑️repo/📚️library/🏗️build/🧭️invocation/🔄️reload`
- `F/🦑️repo/📚️library/🏗️build/🧭️invocation/🔄️reload/🔖️equivalent`
- `F/🦑️repo/📚️library/🏗️build/🧭️invocation/🗓️schedule`
- `F/🦑️repo/📚️library/🏗️build/🧭️invocation/🗓️schedule/🦀️fingerprint`
- `F/🦑️repo/📚️library/🏗️build/🧭️invocation/🗓️schedule/🦀️source`
- `F/🦑️repo/📚️library/🏗️build/🧭️invocation/🛰️plan`
- `F/🦑️repo/📚️library/🏗️build/🧭️selection`
- `F/🦑️repo/📚️library/🏗️build/🧭️selection/👁️watch/🛰️native`
- `F/🦑️repo/📚️library/🏗️build/🧭️selection/📥️closure`
- `F/🦑️repo/📚️library/🏗️build/🧮️task-model`
- `F/🦑️repo/📚️library/🏗️build/🧰️tool-setup/⌨️command`
- `F/🦑️repo/📚️library/🏗️build/🧺️fleet-collect/🔌️real`
- `F/🦑️repo/📚️library/🏗️build/🪪️graph-state/📍️cursor`
- `F/🦑️repo/📚️library/🏗️build/🪪️graph-state/📥️replica`

### `F/🦑️repo/📚️library/📦️packages` (20)

- `F/🦑️repo/📚️library/📦️packages/🟦️typescript/P`
- `F/🦑️repo/📚️library/📦️packages/🟦️typescript/🎮️playground`
- `F/🦑️repo/📚️library/📦️packages/🟦️typescript/🏗️build/🕸️graph`
- `F/🦑️repo/📚️library/📦️packages/🟦️typescript/🏗️build/🕸️graph/📥️inference/🟨️.d.mts`
- `F/🦑️repo/📚️library/📦️packages/🟦️typescript/🏗️build/🧭️selection`
- `F/🦑️repo/📚️library/📦️packages/🟦️typescript/🏗️build/🧭️selection/📥️closure`
- `F/🦑️repo/📚️library/📦️packages/🟦️typescript/💾️storage`
- `F/🦑️repo/📚️library/📦️packages/🟦️typescript/💾️storage/⚡️caching/🚀️bootstrap/📜️script`
- `F/🦑️repo/📚️library/📦️packages/🟦️typescript/💾️storage/⚡️caching/🚀️bootstrap/📦️dependencies`
- `F/🦑️repo/📚️library/📦️packages/🟦️typescript/💾️storage/🔒️enforcement/🏗️compiler`
- `F/🦑️repo/📚️library/📦️packages/🟦️typescript/💾️storage/🔒️enforcement/📦️budget/📥️opening`
- `F/🦑️repo/📚️library/📦️packages/🟦️typescript/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store`
- `F/🦑️repo/📚️library/📦️packages/🟦️typescript/💾️storage/🔒️enforcement/🛠️tools`
- `F/🦑️repo/📚️library/📦️packages/🟦️typescript/📇️inventory/🔍️discovery`
- `F/🦑️repo/📚️library/📦️packages/🟦️typescript/📦️artifacts`
- `F/🦑️repo/📚️library/📦️packages/🟦️typescript/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation`
- `F/🦑️repo/📚️library/📦️packages/🟦️typescript/🚨️policy/🖥️cli`
- `F/🦑️repo/📚️library/📦️packages/🟦️typescript/🦀️cargo`
- `F/🦑️repo/📚️library/📦️packages/🟦️typescript/🦀️cargo/⚡️caching/📦️artifacts/🏗️native-build/📥️published`
- `F/🦑️repo/📚️library/📦️packages/🟦️typescript/🦀️cargo/📥️dependencies/📋️contract`

### `F/🦑️repo/📚️library/P` (18)

- `F/🦑️repo/📚️library/P`
- `F/🦑️repo/📚️library/P/🍞️bun`
- `F/🦑️repo/📚️library/P/🎛️owned-execution`
- `F/🦑️repo/📚️library/P/🔍️probe`
- `F/🦑️repo/📚️library/P/🕸️wasm/🔣️policy`
- `F/🦑️repo/📚️library/P/🦀️cargo/🎟️admission`
- `F/🦑️repo/📚️library/P/🦀️cargo/🎯️exact`
- `F/🦑️repo/📚️library/P/🦀️cargo/🏃️execution`
- `F/🦑️repo/📚️library/P/🦀️cargo/🏃️run`
- `F/🦑️repo/📚️library/P/🦀️cargo/📥️dependencies`
- `F/🦑️repo/📚️library/P/🦀️cargo/📥️dependencies/📋️contract`
- `F/🦑️repo/📚️library/P/🦀️cargo/📥️dependencies/🟢️ready/💾️storage`
- `F/🦑️repo/📚️library/P/🦀️cargo/🔣️policy`
- `F/🦑️repo/📚️library/P/🦀️cargo/🔬️attestation`
- `F/🦑️repo/📚️library/P/🦀️cargo/🚧️boundary`
- `F/🦑️repo/📚️library/P/🦀️cargo/🧪️testing/📦️executable`
- `F/🦑️repo/📚️library/P/🦀️cargo/🧰️native-helpers`
- `F/🦑️repo/📚️library/P/🧭️routing/🚪️entrypoint`

### `F/🦑️repo/🤝️shared-worktree/🔁️replica` (13)

- `F/🦑️repo/🤝️shared-worktree/🔁️replica`
- `F/🦑️repo/🤝️shared-worktree/🔁️replica/🆕️newer-code`
- `F/🦑️repo/🤝️shared-worktree/🔁️replica/📇️book`
- `F/🦑️repo/🤝️shared-worktree/🔁️replica/📣️conflicts/🔒️holds/🛠️resolve`
- `F/🦑️repo/🤝️shared-worktree/🔁️replica/🚒️edit-health`
- `F/🦑️repo/🤝️shared-worktree/🔁️replica/🚒️edit-health/🔌️adapters`
- `F/🦑️repo/🤝️shared-worktree/🔁️replica/🚒️edit-health/🔗️replica`
- `F/🦑️repo/🤝️shared-worktree/🔁️replica/🛬️materialise`
- `F/🦑️repo/🤝️shared-worktree/🔁️replica/🧮️operations`
- `F/🦑️repo/🤝️shared-worktree/🔁️replica/🧯️delete-breaker/🔗️replica`
- `F/🦑️repo/🤝️shared-worktree/🔁️replica/🧳️change-sets/🚦️gate`
- `F/🦑️repo/🤝️shared-worktree/🔁️replica/🧵️module-hold/🔗️replica`
- `F/🦑️repo/🤝️shared-worktree/🔁️replica/🪃️take-back`

### `F/🦑️repo/📚️library/🎛️commands` (11)

- `F/🦑️repo/📚️library/🎛️commands/🔧️setup`
- `F/🦑️repo/📚️library/🎛️commands/🗂️registry/🥾️provision`
- `F/🦑️repo/📚️library/🎛️commands/🛠️dev/🌱️birth`
- `F/🦑️repo/📚️library/🎛️commands/🛠️dev/🎮️playground/🤝️successor/🏁️host`
- `F/🦑️repo/📚️library/🎛️commands/🛠️dev/🎮️playground/🧩️demand/🏭️producer`
- `F/🦑️repo/📚️library/🎛️commands/🛠️dev/🎮️playground/🧩️demand/🏭️producer/💽️admission`
- `F/🦑️repo/📚️library/🎛️commands/🛠️dev/🎮️playground/🧩️demand/🏭️producer/🧱️materialization`
- `F/🦑️repo/📚️library/🎛️commands/🛠️dev/📸️cut`
- `F/🦑️repo/📚️library/🎛️commands/🛠️dev/📸️cut/🔒️xlsx-lock-scope.ts`
- `F/🦑️repo/📚️library/🎛️commands/🛠️dev/📸️cut/🪟️overlay/📏️short`
- `F/🦑️repo/📚️library/🎛️commands/🛠️dev/📸️matrix-source`

### `F/🦑️repo/📚️library/🗂️workspaces` (11)

- `F/🦑️repo/📚️library/🗂️workspaces/🦀️cargo`
- `F/🦑️repo/📚️library/🗂️workspaces/🦀️cargo/🏃️command`
- `F/🦑️repo/📚️library/🗂️workspaces/🦀️cargo/🔒️lock`
- `F/🦑️repo/📚️library/🗂️workspaces/🦀️cargo/🔒️sync`
- `F/🦑️repo/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation`
- `F/🦑️repo/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/👁️witness`
- `F/🦑️repo/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🔒️locked`
- `F/🦑️repo/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody`
- `F/🦑️repo/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/📸️cut`
- `F/🦑️repo/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/📸️replay`
- `F/🦑️repo/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️recipe-memo`

### `F/💻️os/🔌️plugin/🏗️build` (8)

- `F/💻️os/🔌️plugin/🏗️build/📋️plan`
- `F/💻️os/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan`
- `F/💻️os/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/✅️held`
- `F/💻️os/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🏁️completion`
- `F/💻️os/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🔏️retained`
- `F/💻️os/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🔏️retained-browser`
- `F/💻️os/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🧩️prototype/📋️selection.ts`
- `F/💻️os/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🧭️authority`

### `F/💻️os/🔌️plugin/🖨️describe` (8)

- `F/💻️os/🔌️plugin/🖨️describe/🏗️component-build`
- `F/💻️os/🔌️plugin/🖨️describe/🛂️descriptor-emission`
- `F/💻️os/🔌️plugin/🖨️describe/🛠️emitter`
- `F/💻️os/🔌️plugin/🖨️describe/🛠️emitter/🌡️freshness`
- `F/💻️os/🔌️plugin/🖨️describe/🛠️emitter/📋️contract`
- `F/💻️os/🔌️plugin/🖨️describe/🛠️emitter/🤝️release-handoff`
- `F/💻️os/🔌️plugin/🖨️describe/🛠️emitter/🥾️prerequisite`
- `F/💻️os/🔌️plugin/🖨️describe/🧩️component-stage`

### `F/🦑️repo/📚️library/🔍️discovery` (7)

- `F/🦑️repo/📚️library/🔍️discovery/⚗️audit-generator-contracts`
- `F/🦑️repo/📚️library/🔍️discovery/🎁️package-projection`
- `F/🦑️repo/📚️library/🔍️discovery/🔐️taxonomy-authority`
- `F/🦑️repo/📚️library/🔍️discovery/🔑️audit-owned-file-projection`
- `F/🦑️repo/📚️library/🔍️discovery/🔭️repository-scan`
- `F/🦑️repo/📚️library/🔍️discovery/🚏️audit-projection-and-package-contracts`
- `F/🦑️repo/📚️library/🔍️discovery/🧲️registry-catalog-projection`

### `F/💻️os/🔌️plugin/🌐️browser-bundle` (6)

- `F/💻️os/🔌️plugin/🌐️browser-bundle/🏗️materialization`
- `F/💻️os/🔌️plugin/🌐️browser-bundle/🏗️materialization/🚀️commands`
- `F/💻️os/🔌️plugin/🌐️browser-bundle/🏗️materialization/🦀️native-transpile`
- `F/💻️os/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️browser-receipt`
- `F/💻️os/🔌️plugin/🌐️browser-bundle/🏗️materialization/🪶️wasm-opt`
- `F/💻️os/🔌️plugin/🌐️browser-bundle/📦️distribution/📋️inventory`

### `F/💻️os/🔌️plugin/📦️model` (6)

- `F/💻️os/🔌️plugin/📦️model`
- `F/💻️os/🔌️plugin/📦️model/🌱️actor-preparation`
- `F/💻️os/🔌️plugin/📦️model/👓️reading`
- `F/💻️os/🔌️plugin/📦️model/📋️contract`
- `F/💻️os/🔌️plugin/📦️model/📸️provenance`
- `F/💻️os/🔌️plugin/📦️model/🧭️head`

### `F/P/📦️artifacts/🏗️native-build` (5)

- `F/P/📦️artifacts/🏗️native-build`
- `F/P/📦️artifacts/🏗️native-build/🎟️admission/🌱️growth-port`
- `F/P/📦️artifacts/🏗️native-build/🎟️admission/🏗️artifact`
- `F/P/📦️artifacts/🏗️native-build/🧩️component-pass`
- `F/P/📦️artifacts/🏗️native-build/🧩️component-pass/📦️partial-provenance`

### `F/P/📦️packages/🟦️typescript` (5)

- `F/P/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build`
- `F/P/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🎟️admission`
- `F/P/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🧩️component-pass`
- `F/P/📦️packages/🟦️typescript/📦️artifacts/🕸️wasm-build`
- `F/P/📦️packages/🟦️typescript/🧪️testing/🦀️cargo`

### `F/🦑️repo/💻️client/🔌️mcp` (5)

- `F/🦑️repo/💻️client/🔌️mcp/📥️installation`
- `F/🦑️repo/💻️client/🔌️mcp/📥️installation/🛬️adoption`
- `F/🦑️repo/💻️client/🔌️mcp/🔨️build/📍️publication`
- `F/🦑️repo/💻️client/🔌️mcp/🔨️build/🟢️green`
- `F/🦑️repo/💻️client/🔌️mcp/🔨️build/🟢️green/📎️recovery.ts`

### `F/🦑️repo/📚️library/🚨️policy` (4)

- `F/🦑️repo/📚️library/🚨️policy/🏃️runner`
- `F/🦑️repo/📚️library/🚨️policy/🖥️cli`
- `F/🦑️repo/📚️library/🚨️policy/🧩️linters`
- `F/🦑️repo/📚️library/🚨️policy/🧭️entrypoints`

### `F/💻️os/🔌️plugin/📇️registry` (3)

- `F/💻️os/🔌️plugin/📇️registry/🎮️playground/📋️contract`
- `F/💻️os/🔌️plugin/📇️registry/📖️catalog-view`
- `F/💻️os/🔌️plugin/📇️registry/🔎️discovery`

### `F/🦑️repo/🖥️server/🎛️coordinator` (3)

- `F/🦑️repo/🖥️server/🎛️coordinator/🏗️builder/📥️inputs`
- `F/🦑️repo/🖥️server/🎛️coordinator/🏗️builder/📥️inputs/🔌️nx`
- `F/🦑️repo/🖥️server/🎛️coordinator/📦️packages/🟦️typescript/🏗️builder/📥️inputs/🔌️nx`

### `F/P/📦️artifacts/🕸️wasm-build` (2)

- `F/P/📦️artifacts/🕸️wasm-build`
- `F/P/📦️artifacts/🕸️wasm-build/🔌️provider`

### `F/P/🧪️testing/🦀️cargo` (2)

- `F/P/🧪️testing/🦀️cargo/🔌️provider`
- `F/P/🧪️testing/🦀️cargo/🛤️native`

### `F/💻️os/🧑‍💻dev/♻️activation` (2)

- `F/💻️os/🧑‍💻dev/♻️activation`
- `F/💻️os/🧑‍💻dev/♻️activation/📂️paths`

### `.storybook/📖️stories/🧭️coordination` (1)

- `.storybook/📖️stories/🧭️coordination`

### `F/💻️os/🧑‍💻dev/📦️packages` (1)

- `F/💻️os/🧑‍💻dev/📦️packages/🟦️typescript/♻️activation`

### `F/🦑️repo/🧪️test/📦️packages` (1)

- `F/🦑️repo/🧪️test/📦️packages/🟦️typescript/🟨️.d.mts`

### `F/🦑️repo/🧪️test/🟨️.d.mts` (1)

- `F/🦑️repo/🧪️test/🟨️.d.mts`

### `🌎️hub/🚀️local-bootstrap/🏃️execution` (1)

- `🌎️hub/🚀️local-bootstrap/🏃️execution`


## Remeasured 2026-12-23, evening (replaces the figures above)

Other work has removed edges since the morning (among them `🎟️mcp.ts` → `🌱️birth` and three out of `📸️cut`). From the live tree now: largest cycle **224** files (5.3 MB, 558 internal imports), and **5** edges bring it to 25, the same floor 13 edges reached before. Closure of caller/child: 3231 files / 32.9 MB, with the five cuts 2748 / 28.6 MB. So the cut alone still does not make those checks light; the cycle stops growing and each part can then be trimmed on its own.

Paths are below `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`. Order is the greedy order; the number is the largest cycle afterwards. Each was read at both ends.

| # | Edge | What crosses | Cut | Cycle |
| --- | --- | --- | --- | --- |
| 1 | `🏗️build/🌐️remote-execution/🚢️status` → `…/🛰️sidecar/🎛️runtime` | lazy, one function: `remoteExecutionSidecarWatchV1` (a closure digest) | move it with its entry, restart-scope and inert helpers into a leaf `🛰️sidecar/👁️watch`; runtime and status import the leaf | 121 |
| 2 | `🏗️build/🧮️task-model` → `🏗️build/🕸️graph` | `resolveBuildTargetV1`, which `🕸️graph` only re-exports from `🎯️resolve` | import `🕸️graph/🎯️resolve` directly (one line; `🎯️resolve` needs model types and `📜️contract` only) | 95 |
| 3 | `🎛️commands/🛠️dev/📸️cut/🪟️overlay/📏️short` → `🏗️build/📸️snapshot` | `readSnapshotPolicyV1` (validates `🔣️.json` against its schema) | move reader, type and both JSON imports into a leaf `📸️snapshot/🎚️policy` | 64 |
| 4 | `🏗️build/🌡️host-capacity` → `⚡️caching/🚀️bootstrap/🎛️dashboard/📦️installation` | lazy, `dashboardInvocation`, a pure function of the arguments | move it into a leaf `📦️installation/🧭️invocation` | 43 |
| 5 | `🎛️commands/🛠️dev/📸️cut` → `📸️cut/🔒️xlsx-lock-scope.ts` | lazy, `xlsxSnapshotLockSettlerV1`, which reaches into the OS plugin | the cut takes the settler as a port; the caller that knows XLSX passes it | 25 |

Cuts 1, 3 and 4 move a symbol (no re-export left behind), 2 changes one specifier, 5 changes a port. 1, 2 and 4 touch the build and graph lanes, so they wait for their owners. No type check was run.
