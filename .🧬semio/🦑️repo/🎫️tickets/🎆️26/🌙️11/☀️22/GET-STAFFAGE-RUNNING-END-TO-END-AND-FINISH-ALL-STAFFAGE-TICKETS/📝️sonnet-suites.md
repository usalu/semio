# 📝️ sonnet-suites (2026-12-13)

Lane `sonnet-suites`: typecheck, every test folder under `S/🧪️tests`, React and site suites, DWG cargo tests. Live table below (updated as runs finish). Scripts in `🧰️sonnet-suites/` (`run-batch.sh`, `run-all.sh`, `restore-features.py`, `snapshot-restore.py`); copies of every file repaired against the replica reset in `🧰️sonnet-suites/landing/<repo path>`.

## Blockers found and removed first (infrastructure and replica resets, not staffage code)

The first 30 minutes found `repo test-file` red for every folder. Causes, in order:
1. test-file policy `🔣️.json` had `pool` but its schema (`🧬️schema/🔣️.json`) was reset without it: "/pool is not allowed". Schema entry restored (landing: `landing/test-file-schema/schema.json`).
2. Two framework files were reset to an older state than HEAD (`💾️storage/🍎️image/🧩️shard` export of `nativeImageBudgetNowBytesV1`, the package re-export): restored from HEAD; 22 further framework files of the 10:44 to 10:48 reset restored from HEAD. Later the coordinator restored the boundary schema.
3. 28 of 32 staffage features had lost their tags: 27 restored from the shared store (the `base` blob of the g1-m05 reset event), inertial-consistency from `~/Library/Caches/semio-staffage-safety`, multiview-sheet from commit 0aa757588225; two-node-gagge and respiration from the safety copy; dwg-format re-authored by hand (never committed with tags; ids = adapter keys `container-model|sheet|empty|large`, `bit-codes`, `json-text`, plus the two crate scenarios).
4. Oracle registry `🔮️oracles/🔣️.json` was at the committed state: re-added `numpy-staffage-clip-keys`, `three-staffage-clip-keys`, `numpy-scipy-shapely-staffage-loft-shape` and the capabilities `staffage-dwg-format` (ezdwg), `staffage-dimension` (jsdom) by hand.
5. Stale files that the reset brought back next to their relocated successors (taxonomy breach "Unknown file inside a test case"): `flow-exports/🧱️expect.ts`, `flow-obstacles/🧱️mesh.ts`, `print-size/🧰️d3-format.d.ts`, `multiview-coverage/{⚓️landmarks,📊️matrix,🔎️scan,🖨️proofs,🗃️cells,🧰️,🪞️derived}.ts`, `three-views/🧰️.ts`, `plan-projection/🐍️.py`, and the cargo duplicates `dwg-format/🦀️.rs`, `dwg-reopen/🦀️.rs` (they live in the crate `🧪️cargo/`); 86 test, module and fixture files whose live content equalled HEAD but whose 01:50 safety copy differed were restored from the safety copy.
