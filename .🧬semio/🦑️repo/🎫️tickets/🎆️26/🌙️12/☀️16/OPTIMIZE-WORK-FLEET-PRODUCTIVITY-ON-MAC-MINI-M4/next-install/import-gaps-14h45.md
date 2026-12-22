# Import gaps after the returns (12-21 14:45)

Check: bun bundle of every code module published since the hub came back (82 entries) plus the build agent's worker and the trampoline; tool `close-gaps.py`, then `import_gate.py` inside `land-ours.py`.

## Landed (base checked, rollback copies under ~/.local/share/semio/land-ours-rollback/3f08bbea4d32/)
| time | path | from | kind |
|---|---|---|---|
| 14:40:08 | 🏗️build/🦀️test-rust/📸️retained/🚚️transport/🚦️qualification/🪧️properties.ts | m03 | new module the worker imports |
| 14:41:05 | 🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts back to m07's 6bdc1b9d | store | m15's unfinished base-less version imported publicationPhasedV1, exported nowhere |
| 14:43:03 | 🌐️remote-execution/👷️worker/🧹️maintenance/🔍️eligibility/🟦️.ts + schema | m03 | new modules the worker imports |
| 14:44:02 | 📥️source/🎟️admission/🟦️.ts (+thinAdmittedCargoSelectionV1) | m10 | exporter of m10's published wasm-build |
| 14:44:39 | 🛰️fleet-fetch/🟢️green-generation/🟦️.ts (+greenInstallSourcePolicyV1) | m15 | exporter of m15's client green/release |
| 14:49:02 | 🗃️unit-cache/🔁️refused-unit/🟦️.ts (+compilerAttemptMeasurementsV1) | m03 | exporter of m03's unit-cache core/script |
| 14:49:02 | 🛠️dev/🌱️birth/🧫️fixtures/playground-native-raster.json | m21 | new fixture a test imports |

## For review (the origin's version is not a pure superset; authors' work in progress)
- 🎮️playground/📸️prepared (+ 2 tests) import preparedWgpuRequestSelectionV1 from 🧊️wgpu/📋️selection: m21's version lacks it too.
- 📸️prepared and 📡️scan-feed/⚛️react tests import reactPlayground*V1 from ⚛️react/🟦️.ts: m21's version drops live lines.
- 🚦️trampoline/🧪️tests/current-witness.test.ts imports startVerdictV1: m21's trampoline drops live lines (the export is missing in m07's and m15's version alike; not caused by the revert).
- 🕳️blind-journal/🧪️tests/🟦️.test.ts imports contentRunsV1: m15's implementation drops live lines.
- 🖱️ui/🧬️contract/🧵️retained/🧪️testing/📖️source-text imports three `?raw` fixtures that m04 lacks (m04 is off).
All of these are tests or dev tooling, not the build agent.
