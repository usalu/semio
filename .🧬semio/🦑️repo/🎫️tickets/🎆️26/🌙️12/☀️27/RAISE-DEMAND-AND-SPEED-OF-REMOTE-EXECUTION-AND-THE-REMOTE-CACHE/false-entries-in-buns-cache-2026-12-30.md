# 🧊️ False entries in Bun's shared translation cache on the hub, 30 December 2026

By remote-cache-exec. Bun keeps the translation of a file in `~/Library/Caches/bun/@t@`, found by the content of the source. When a stage is laid over live by a plugin (`onResolve`), the translated text contains absolute paths into the stage. A later direct `bun` run with the same source text then loads those stage files instead of live, without a word.

- **Not affected:** everything started through `repo`; its launcher sets `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`.
- **Affected:** direct `bun` calls on the hub from the time of the entry until 30 December, 12:24 (today's) or 12:34 (the older ones), if the source file still had that text. Other machines have caches of their own and were not looked at.
- All 38 entries are moved aside, none deleted: 21 of today, 17 older. At 12:34 no running process used one of the nine older stages.
- **Repair:** `overlay.ts` in this folder (and its twin in the scratch folder) now refuses to run without that variable. Checked: without it an error, with it 6 tests pass and no new entry.
- Other scripts with `onResolve` lie in tickets of other people (above all JACK-PRODUCTION-READINESS-AND-PAGES-RELEASE and GET-GL-TF-ARTIFACT-EDITOR-PRODUCTION-READY); not checked whether they redirect to stages, not changed.

The source file is found by comparing words; "likeness" says how sure that is. Below 0.8 it is a guess.

| Since | Stage | Source file | Likeness | Loads from the stage |
|---|---|---|---|---|
| 12-26 09:19 | owner-hang-2-stage | …/📚️library/🏗️build/🕸️graph/📥️inference/🔎️owner-discovery/🟨️.mjs | 0.91 | …/🕸️graph/📥️inference/🔎️owner-discovery/🔗️shared-edges/🟨️.mjs |
| 12-26 09:50 | owner-hang-2-stage | …/📚️library/🏗️build/🕸️graph/📥️inference/🔎️owner-discovery/🟨️.mjs | 0.91 | …/🕸️graph/📥️inference/🔎️owner-discovery/🔗️shared-edges/🟨️.mjs |
| 12-27 11:31 | live-red-tests-stage | …/📚️library/🏗️build/🚉️land/⚖️suite-law/🧪️tests/🟦️.ts | 0.44 | …oducts/🦑️repo/🔨️modules/📚️library/⚡️caching/🗂️suites/🔣️.json |
| 12-27 11:31 | live-red-tests-stage | …/📚️library/🏗️build/🗂️suites/🧪️tests/🟦️.ts | 0.96 | …oducts/🦑️repo/🔨️modules/📚️library/⚡️caching/🗂️suites/🔣️.json; …products/🦑️repo/🔨️modules/📚️library/🏗️build/🗂️suites/🔣️.json |
| 12-27 11:31 | live-red-tests-stage | …/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️outputs/🧪️tests/📋️registration/🟦️.ts | 0.18 | …products/🦑️repo/🔨️modules/📚️library/🏗️build/🗂️suites/🔣️.json |
| 12-27 12:38 | live-red-tests-stage | not found | 0 | …️build/🌡️host-capacity/🧪️tests/📈️unit-growth/queued-age.json |
| 12-27 12:46 | graph-fixture-stage | not found | 0 | …orage/%F0%9F%94%A7%EF%B8%8Fcustody/%F0%9F%9F%A8%EF%B8%8F.mjs; …y/🏗️build/📥️inputs/💾️storage/🧪️tests/🔏️closure/📋️schema.json; …ry/🏗️build/📥️inputs/💾️storage/🧪️tests/🔏️closure/🧫️cases.json |
| 12-27 12:46 | graph-fixture-stage | not found | 0 | …orage/%F0%9F%94%A7%EF%B8%8Fcustody/%F0%9F%9F%A8%EF%B8%8F.mjs; …y/🏗️build/📥️inputs/💾️storage/🧪️tests/🔏️closure/📋️schema.json; …ry/🏗️build/📥️inputs/💾️storage/🧪️tests/🔏️closure/🧫️cases.json |
| 12-27 12:47 | remote-lock-schema-stage | 🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🕸️units/📦️package/🌱️environment/🧬️schema/🔣️json/🟦️.ts | 1.0 | …mote-execution/🚀️offload/🛰️remote-operation/🧬️schema/🔣️.json |
| 12-27 12:48 | live-reds-remote-stage | 🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🕸️units/📦️package/🌱️environment/🧬️schema/🔣️json/🟦️.ts | 1.0 | …remote-execution/🚀️offload/🛰️remote-operation/📐️policy/🟦️.ts; …mote-execution/🚀️offload/🛰️remote-operation/🧬️schema/🔣️.json; …modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🟦️.ts and more |
| 12-27 13:06 | live-red-tests-stage | not found | 0 | …️build/🌡️host-capacity/🧪️tests/📈️unit-growth/queued-age.json |
| 12-27 19:17 | promotion-exit-cause-stage | not found | 0 | …️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🩺️cause/ |
| 12-27 19:18 | promotion-exit-cause-stage | …/📚️library/🏗️build/🏡️resident/🧪️tests/🔤️plan-keys/🟦️.ts | 0.5 | …️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧬️schema/🔣️.json |
| 12-27 19:24 | promotion-exit-cause-stage | …/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🍽️serving/🟦️.ts | 0.62 | …️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧬️schema/🔣️.json |
| 12-27 20:52 | damaged-names-guard-stage | …/📚️library/🏗️build/🚉️land/🟦️.ts | 0.58 | …/🔨️modules/🤝️shared-worktree/🚧️boundary/🧨️damaged-name/🟦️.ts |
| 12-29 06:58 | relay-one-snapshot-stage | 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛰️relay/🟦️.ts | 0.86 | …️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts |
| 12-29 07:44 | our-git-never-waits-for-the-monitor-stage | not found | 0 | …ules/🏃️process/🧰️tools/🧪️tests/🧫️fixtures/🌿️git-monitor.json |
| 12-30 07:13 | lay/sum | …/📚️library/🏗️build/🗄️cas/🗃️store/🟦️.ts | 0.65 | …🔨️modules/📚️library/🏗️build/🗄️cas/🗃️store/🗜️compressed/🟦️.ts |
| 12-30 07:13 | lay/sum | …/📚️library/🏗️build/🗄️cas/🗃️store/🗜️compressed/🟦️.ts | 0.82 | …les/📚️library/🏗️build/🗄️cas/🗃️store/🗜️compressed/🍎️pieces.ts; …️library/🏗️build/🗄️cas/🗃️store/🗜️compressed/🧬️schema/🔣️.json |
| 12-30 08:45 | declines-are-no-failures-stage | 🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🕸️units/📦️package/🌱️environment/📖️references/🧪️testing/🔣️json/🟦️.ts | 0.5 | …build/🌐️remote-execution/🗓️scheduler/🚰️drain/🧪️tests/🔣️.json; …dules/📚️library/🏗️build/🌐️remote-execution/🗓️scheduler/🟦️.ts |
| 12-30 09:16 | store-admits-what-a-file-takes-stage | …/📚️library/🏗️build/🗄️cas/🗜️packed/🧪️tests/🟦️.ts | 0.58 | …🔨️modules/📚️library/🏗️build/🗄️cas/🗃️store/🗜️compressed/🟦️.ts; …ducts/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🗃️store/🟦️.ts |
| 12-30 09:22 | restored-operations-hold-their-inputs-stage | …/📚️library/🏗️build/🌐️remote-execution/🧪️tests/🧮️single-charge/🟦️.ts | 0.26 | …dules/📚️library/🏗️build/🌐️remote-execution/🗓️scheduler/🟦️.ts |
| 12-30 09:22 | restored-operations-hold-their-inputs-stage | …/📚️library/🏗️build/🌐️remote-execution/🧪️tests/🧮️single-charge/🟦️.ts | 0.26 | …dules/📚️library/🏗️build/🌐️remote-execution/🗓️scheduler/🟦️.ts |
| 12-30 09:23 | store-counters-are-folded-stage | …/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/📈️metrics/🧪️tests/🟦️.ts | 0.94 | …brary/🏗️build/🌐️remote-cache/🛰️fleet/🧮️client-counters/🟦️.ts; …library/🏗️build/🌐️remote-execution/🛰️sidecar/📈️metrics/🟦️.ts; …ts/🦑️repo/🔨️modules/📚️library/🏗️build/📈️counter-ledger/🟦️.ts |
| 12-30 09:23 | store-counters-are-folded-stage | …/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🧮️client-counters/🟦️.ts | 0.76 | …ts/🦑️repo/🔨️modules/📚️library/🏗️build/📈️counter-ledger/🟦️.ts |
| 12-30 09:23 | store-counters-are-folded-stage | …/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/📈️metrics/🟦️.ts | 0.9 | …brary/🏗️build/🌐️remote-cache/🛰️fleet/🧮️client-counters/🟦️.ts; …ts/🦑️repo/🔨️modules/📚️library/🏗️build/📈️counter-ledger/🟦️.ts |
| 12-30 09:24 | store-counters-are-folded-stage | …/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/📈️metrics/🧪️tests/🟦️.ts | 0.96 | …brary/🏗️build/🌐️remote-cache/🛰️fleet/🧮️client-counters/🟦️.ts; …library/🏗️build/🌐️remote-execution/🛰️sidecar/📈️metrics/🟦️.ts; …ts/🦑️repo/🔨️modules/📚️library/🏗️build/📈️counter-ledger/🟦️.ts |
| 12-30 09:24 | store-counters-are-folded-stage | …/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/📈️metrics/🧪️tests/🟦️.ts | 0.97 | …brary/🏗️build/🌐️remote-cache/🛰️fleet/🧮️client-counters/🟦️.ts; …library/🏗️build/🌐️remote-execution/🛰️sidecar/📈️metrics/🟦️.ts; …ts/🦑️repo/🔨️modules/📚️library/🏗️build/📈️counter-ledger/🟦️.ts |
| 12-30 09:37 | mcp-light-front-r2-stage | 🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/📤️publication/📥️sources/🧬️schema/🔣️json/🟦️.ts | 1.0 | …work/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🚪️gateway/🟦️.ts; …ucts/💻️os/🔨️modules/🌉️mcp/📡️stdio/🚪️gateway/🧬️schema/🔣️.json; …mework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🪶️front/🟦️.ts and more |
| 12-30 10:18 | stopped-runs-teach-their-peak-stage | …/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧪️tests/🧭️another-worker/🟦️.ts | 0.64 | …/🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts |
| 12-30 10:18 | stopped-runs-teach-their-peak-stage | not found | 0 | …ild/🌐️remote-execution/🚀️offload/🔬️checkout-test/⚖️ask/🟦️.ts |
| 12-30 10:19 | stopped-runs-teach-their-peak-stage | …/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧪️tests/🏓️bounced-placement/🟦️.ts | 0.9 | …/🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts |
| 12-30 10:19 | stopped-runs-teach-their-peak-stage | …/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧪️tests/🟦️.ts | 0.92 | …/🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts |
| 12-30 10:19 | stopped-runs-teach-their-peak-stage | …/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧪️tests/🧭️another-worker/🟦️.ts | 0.64 | …/🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts |
| 12-30 10:20 | stopped-runs-teach-their-peak-stage | …/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧪️tests/🔮️need-and-wait/🟦️.ts | 0.96 | …/🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts |
| 12-30 10:20 | stopped-runs-teach-their-peak-stage | …/📚️library/🏗️build/🚉️land/⌨️command/🟦️.ts | 0.8 | …cts/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🛰️remote/🟦️.ts |
| 12-30 10:20 | stopped-runs-teach-their-peak-stage | …/📚️library/🏗️build/🚉️land/🛰️remote/🟦️.ts | 0.56 | …ild/🌐️remote-execution/🚀️offload/🔬️checkout-test/⚖️ask/🟦️.ts; …/🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts |
| 12-30 10:22 | stopped-runs-teach-their-peak-stage | …/📚️library/🏗️build/🔬️test-file/🧪️tests/🌐️remote/🟦️.ts | 0.89 | …️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🌐️remote/🟦️.ts |
