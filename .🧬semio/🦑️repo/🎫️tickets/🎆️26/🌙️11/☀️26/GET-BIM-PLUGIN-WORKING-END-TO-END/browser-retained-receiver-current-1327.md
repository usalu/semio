# Browser Retained Receiver Current-Tree Audit

At inspection the original 5f47 publisher port 16309 was closed. A new exact-cut source holder was acquired in managed run `20261210T132246264Z-19785-tz2pts`, PID 19792, until approximately 15:22 UTC. The source hold does not itself issue a received playground child capability.

The current root dev router `🎛️commands/🛠️dev/🟦️.ts:70-84` invokes `withPreparedPlaygroundCutChildV1` for any root source-cut request. The received child route requires an issued cut, control, execution root and demand channel (`♻️activation/🌐️serve/🟦️.ts:97-108`), and selects the cut-specific product directory. The global `serveExisting` branch (`🎮️playground/🟦️.ts:695-708`) uses global catalog and activation and `runExisting`, not the cut-bound received route. Therefore no verified production entry was found that serves the old cut artifact without the prepared owner.

The cache cut root `.cache/b/p/m/c/5f47d07cc8c22f8015836e29c9339a5df1602e97f4651a768741796f7ce87e32/browser/prototype` exists; its `modules/🏬️bim` contains JS, bridge, three Wasm cores and receipts; `instances/19a1b2307f4abf2d/bim` contains activation, extensions, modules and a lease file, and `runtime/react/bim` contains activation. Cached existence does not establish a live serving lease or authorize an entry.

The following textual preimage comparison independently examined each staged patch against the current tree. All 37 existing-file hunks match; 11 new-file destinations are absent. This is not a combined-patch apply, compile or test, and the proof patch is an isolated orchestration candidate rather than necessarily a required production file. Demand and service patches target the same producer and may need reconciliation.

- `browser-retained-completion.patch`: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🏁️completion/🟦️.ts` — 5/5 preimage hunks
- `browser-retained-completion.patch`: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🏁️completion/🧪️tests/🟦️.test.ts` — 1/1 preimage hunks
- `browser-retained-demand.patch`: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧩️demand/🏭️producer/🟦️.ts` — 1/1 preimage hunks
- `browser-retained-materializer.patch`: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts` — 5/5 preimage hunks
- `browser-retained-model.patch`: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/👓️reading/🟦️.ts` — 2/2 preimage hunks
- `browser-retained-producer.patch`: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧩️demand/🏭️producer/🧱️materialization/🟦️.ts` — missing
- `browser-retained-reader.patch`: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🔏️retained-browser/🟦️.ts` — missing
- `browser-retained-reader.patch`: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🏁️completion/👓️reading/🟦️.ts` — 3/3 preimage hunks
- `browser-retained-reader.patch`: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🏁️completion/🧪️tests/completion-group.test.ts` — 1/1 preimage hunks
- `browser-retained-serve-proof.patch`: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️retained-serve/🟦️.ts` — missing
- `browser-retained-serve-proof.patch`: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️retained-serve/🧬️schema/🔣️.json` — missing
- `browser-retained-service.patch`: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧩️demand/🏭️producer/🟦️.ts` — 1/1 preimage hunks
- `browser-retained-successor-run.patch`: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🤝️successor/🟦️.ts` — missing
- `browser-retained-whole-admission.patch`: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧩️demand/🏭️producer/💽️admission/🟦️.ts` — missing
- `browser-successor-ack.patch`: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🤝️successor/🟦️.ts` — missing
- `browser-successor-ack.patch`: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🤝️successor/🧬️schema/🔣️.json` — missing
- `browser-successor-child.patch`: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🧬️schema/📨️child.json` — 1/1 preimage hunks
- `browser-successor-child.patch`: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts` — 6/6 preimage hunks
- `browser-successor-compatibility.patch`: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🤝️successor/🤝️compatibility/🟦️.ts` — missing
- `browser-successor-entry.patch`: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🤝️successor/📥️captured/🟦️.ts` — missing
- `browser-successor-host.patch`: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🤝️successor/🏁️host/🟦️.ts` — missing
- `browser-successor-route.patch`: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧬️schema/🔣️.json` — 1/1 preimage hunks
- `browser-successor-route.patch`: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🟦️.ts` — 1/1 preimage hunks
- `browser-successor-serve.patch`: `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🌐️serve/🟦️.ts` — 7/7 preimage hunks
- `browser-successor-verify.patch`: `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🪪️instance/✅️sourcing/🟦️.ts` — 2/2 preimage hunks

The staged current-host loader, source and model authority, artifact group, host admission, child protocol, route and authenticated receiver must still be integrated and tested. The staged successor also assumes a live original publisher, which is absent here; its handover assumptions must be reassessed for recovery. No build, server, test or signal was started.
