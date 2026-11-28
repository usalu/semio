# Sealed handback panic on load (2026-11-28)

Symptom: hub wasm d68d805d (built 11:58, published 18:22) panicked on every document load with `sealed source requires original granted handback` (`🧰️framework/🔨️modules/🌱️value/♻️retirement/🔗️arc-custody/🔒️sealed/🦀️.rs:175`, Drop debug assert), so every browser scenario stalled at the initial load.

Resolution: the hub rebuilt from current source at ~20:00 (includes the retirement and controlled-retirement edits of 16:43 by another worker) no longer panics. Evidence: `process-interactions.json` on the 20:00 hub, tag `s2000-interactions`: runner status 0, 16/16 steps passed, 0 `handback` lines in `🗑️generated/s2000-interactions-live.txt`.

Native repro attempts (`fb-sh1`, `fb-sh2`) never got past compilation: every attempt was SIGTERMed by the memory guard while other process3d editor test jobs held the machine. Stopped once the browser evidence settled the question; no source change made for this item.
