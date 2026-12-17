# Receipt drop and instance seed disagreement, 2026-12-13

## Symptom

The generation3d dev server on 6018 answered 503 "Extension generation is not committed" for the math and brep extension descriptors (guard `committedExtension`, `🚀️activation-vite-plugin/🏭️runtime/🟦️.ts`).

## Findings

1. **The shared receipt dropped the plugins because they were no longer prepared, not because activation loses unchanged rows.** `🏃️execution/🟦️.ts` (the `activate` script) builds the receipt from `healthyPreparedComponents(...).prepared` only, so any plugin whose staged build is `stale` or `incompatible` is excluded and its previous row disappears. The activate log of the chain run shows the verdicts: `flow`, `flow-extension-brep` and `flow-extension-math` are `stale — built from older sources` (other agents changed flow example artifacts and sources under them), the other extensions and the playbooks are `incompatible` (host-guest contract file `🔨️modules/🧵️job/⏱️context/🦀️.rs` changed). Only `procedural`, rebuilt by the chain, is prepared. The exclusion is intended (a stale build must not be activated). The receipt therefore does describe exactly the activated plugins; the plugins just have to be rebuilt.
2. **The real defect is the instance seed (`🪪️instance/🟦️.ts`, `seedServeInstanceV1`).** It swapped in the whole shared `extensions` tree (including installs of plugins the shared receipt no longer activates) and staged only rows of the shared receipt, leaving every other row of the instance's own previous receipt untouched. So the instance kept a math row (`5cd8d583…`, rebuiltAt 1797124798041, from an earlier own build) while its install was replaced by the shared install (`04f03a4a…`, installedAt 1797124786013), and the shared receipt had no math row to fall back on (`installed(owned) || installed(seeded)` both false), hence the 503.

## Fix

`seedServeInstanceV1` now makes the instance agree with the shared receipt it is seeded from:

- the instance receipt is first reduced to the rows whose plugin the shared receipt activates (rebuiltAt of kept rows preserved by `nextActivationReceipt`);
- the extensions tree is seeded with only the install directories of the plugins the shared receipt activates (`swapIn` takes an optional name filter).

Installs and receipt rows of an instance are therefore always the same set of plugins, and no install survives its row.

## Test

`🪪️instance/🧪️tests/🟦️.ts`, `serve instance reseeding`, driven by `isolation.reseed` in the language-agnostic `🧪️tests/🧫️fixtures/🔣️.json` (activated, retired and stray install names plus the expected receipt plugins and installs). Seeds twice (all plugins, then only the activated one) and asserts the instance receipt rows and the extensions directory. Result: 12 pass, 0 fail, 1 skipped (long-level browser test) via `repo test-file`.

## End to end

See the final section, appended after the run.

### Run (2026-12-13, 10:20 to 13:05)

- Server on 6018 stopped; `prepare` (1 of 13 prepared, 12 excluded) and `activate` (1 completed component: procedural) re-run behind `repo capacity run --memory=1500`.
- The excluded plugins are the cause of the absent rows: `flow`, `flow-extension-brep`, `flow-extension-math` are `stale` (flow artifact examples and sources changed by other agents after their build), all other extensions and the playbooks are `incompatible` (host-guest contract file `🔨️modules/🧵️job/⏱️context/🦀️.rs`). They need a rebuild; `prepare` and `activate` never rebuild.
- Rebuild attempts (`g3d-rebuild-all.sh`, grants lowered from 3000 to 1900 MB because 3000 and 2400 MB exceeded what the host could provide): the flow component build failed three times on compiler image space, not on code: the rust cache image (30.5 GiB) is held by other agents' cargo lanes (a 13-17 GiB test lane plus mine), leaving 1.6-7.6 GiB while the native build needs 2 GiB reserve at staging and 6.7 GiB predicted. `repo cache gc` reclaimed the one idle lane (5.9 GiB) and no more because the others are active. Math and brep were never reached.
- Server restarted with `g3d-serve.sh` (log `🗑️generated/serve-fix.out`), pid listening on 6018. The reseeded instance receipt now lists only `procedural` and its extensions tree holds no install, so installs and receipt agree. Math and brep descriptors now answer 404 `descriptor-not-found` (was 503 "not committed": the inconsistent half-state is gone); they cannot answer 200 until flow, math and brep are rebuilt and activated.
- Next: when the rust image has at least 7 GiB free, run `G3D_GRANT_MB=1900 sh $T/g3d-rebuild-all.sh` (flow, math, brep, then procedural, session, prepare, activate), then restart `g3d-serve.sh`.
