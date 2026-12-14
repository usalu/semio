# Lane sonnet-engine-3d (2026-12-12)

Full report: `☀️10/ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE/📝️final-2026-12-12.md`.

- `repo run @semio-tech/framework-3d-js:test`: the `node` red is gone (pinned Node 24.15.0 is provisioned by the repo bootstrap and found); the MCP run then hit a stale sealed implementation snapshot (cache budget schema 32 vs 128 GiB, healed once the tiers module was repaired) and finally a graph slice capacity wait; the same config ran green through `repo test-file --level=long`: 47 of 47 files (one real fix: `Math.hypot` in `viewer/🎭️stage/🟦️.ts`).
- Kernel GPU test (Chromium 1248 already provisioned by `repo tools`) ran and passed, not skipped.
- Staffage library at long: 138 files; 91 passed in the first pass, 22 more after re-run, `structure-projection` fixed (surface-only bones are no members in `🏗️structure/🟦️.ts`), `model-scales` green; remaining reds are test-contract migration, oracle parity drift after people catalog edits, 900 s case budget of `--level=long` for catalog-wide cases, and the DWG wasm build blocked by a repo promotion in flight (table in the final report).
- React: 48 of 49 green; the long-gated skipped test is `catalog-loading` "loads the authored archive as one ready row per manifest entry ..." and exceeded the `repo test-file` running budget (cancelled, no assertion failure).
- IoU of panel-radiator, sectional-garage-door, spiral-stair: stale numbers (0.468 / 0.320 / 0.687 and 0.732) are superseded by `📝️components-iou.md` which measures all three passing; no modelling hand-over needed.

Files changed: `🧰️framework/🔨️modules/🧊️3d/🗿️model/🖥️viewer/🎭️stage/🟦️.ts`, `🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts`, `🧰️sonnet-engine-3d/*`.
