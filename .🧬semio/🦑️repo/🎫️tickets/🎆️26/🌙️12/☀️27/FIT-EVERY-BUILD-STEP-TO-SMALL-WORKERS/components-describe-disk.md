# 💽️ What `components describe --profile release` writes, and a leaner way

28 December 2026, about 06:30 (hub clock). By reading and from records. Nothing was built, changed or deleted.
**[R]** read in the code, **[F]** from a record or an existing folder, **[G]** guess.

**In short:** 10 GB saved per run **cannot be shown**. The authored estimate for one component build is 5.9 GB cold, 3.2 GB warm. The description itself needs neither the release profile nor the browser facet, so the cheap change is how it is called.

Files: `D` = `plugin/🏗️build/🧩️driver-stages/🟦️.ts`, `S` = `plugin/🖨️describe/🧩️component-stage/🟦️.ts` (`plugin` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`), `P` = `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass`, `L` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`.

## 1. What it writes (D:515 `describeComponentsV1`, D:275)

On a macOS worker the "compiler image" is `~/.l/<checkout>/x/p-16c1dec9/fixed.dmg` [F], not `.cache/b/r` (near empty on m07 and m20 [F]).

| What | Where | Size |
|---|---|---|
| Cut of the sources, at most 3, clones (`📸️checkout-snapshot/🟦️.ts:467`) | `~/.l/<checkout>/c/<id>` | little at first; keeps old blocks alive [G] |
| Release units of everything below the component | image, unit cache `u/` | most of the growth; 1–6 GB [G] |
| Lane (target and build), one per crate set and profile | image, `u/l/<id>` | hub release lanes 0.11–0.16 GB, outputs held elsewhere [F] |
| Run folder: linked wasm, stage work, logs | image, `components/runs/w…` | "about a gibibyte" (its schema) [R] |
| Stage cache (describe, transpile, `wasm-opt`) | image, `components/` | not measured |
| Descriptor emitter (D:300) and, for browser, native transpiler (D:305), in release | image, products | not measured |
| Browser modules and models | `.cache/b/p` | stdio about 0.5, wfc about 0.7 (prototype figures) [F]; on m07 and m20 this image is already fully allocated (25.8 GB), so no new host space [F] |
| Committed pair, only if different (S:151) | plugin folder in git | small [R] |

All of the image rows together: the headroom policy expects **5.9 GB cold, 3.2 GB warm** per component build (`L/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🏦️headroom/🧬️schema`, `classPriors`) [R]. `~/.l/…/s` holds stages; I found no write to it by this command [G].

## 2. The release build

- **Lane:** pooled, kept, separate per profile (`…/🧵️lane/🧱️component/🟦️.ts`, flavour from the build folder). `describe` never asks for a fresh one (D:336) [R].
- **Caches:** release units are looked up and published, locally and in the fleet store. Hub release lanes, first build each: 67, 44, 26, 72 and 2 % of units served [F]. So "nobody builds release" is not quite true, but the share varies widely. The linked component is also reused when its inputs are unchanged (D:346) [R].
- **Why misses:** release and prototype are different keys, so prototype work of the fleet does not help a release build [R for the separate flags, G for the effect]. Hub logs also show uploads held back ("breaker: down", "observes-compiler-resources") [F].
- **Settings:** release components are opt `s`, 16 units, no LTO; prototype is opt `s`, 16 units, thin LTO, except a list without (`…/🎚️mode/🦀️profile`) [R]. A release unit is not much bigger; the cost is building a **second set**.
- **Shrinking:** deleting inside the image is not the same as free host space. The reclaim detaches and re-attaches an idle image and refuses a busy one (`🍎️image/♻️reclaim/🟦️.ts:28`) [R]. The workers' give-back leaves the compiler store out [F, `where-the-gigabytes-2026-12-28.md`]. Whether macOS returns blocks of this raw image while mounted: not checked.

## 3. Clean-up

| Item | End or failure | After a kill | Below the disk floor |
|---|---|---|---|
| Stage work `w/<package>` | removed (D:141) | stays | — |
| Run folder | all but report and owner record (`endRunV1`, `P/🟦️.ts:1763`), unless clean-up itself failed | stays; a later run that is short of room trims it, 10 min old at least (`P/💾️storage-gate/🧹️stale-runs`) | plain removal, works |
| Lane | kept; marked held after a failure | kept; idle ones trimmed by count and quota | idle lanes are shed |
| Unit cache, stage cache | kept | kept | unit cache: capacity collector in the image. Stage cache: no removal found (collector not read) |
| Source cut | kept | kept | pruned only **at the next capture**: more than 3, over 8 GiB, or under 20 GiB free; never a held one |

All of this frees room inside the image. None of it promises host space.

## 4. Who needs `--profile release`?

**Not the description.** `describe` runs in "write" mode in both profiles (D:515, S:151), and its own messages offer `--profile prototype`. Release is needed by the `release` pipeline and the release closure builds, which **verify** shipped bytes against the committed pair (S:142); they do not call `components describe`. Equality of the two profiles is demanded by `components profile-independence` (`plugin/📦️model/⚖️comparison/🟦️.ts:50`), a sample of 8. I found **no record that it ever ran**; if the profiles differed, the next release would fail and name the paths. m02 describes with `prototype` now, m10 did at 04:01 [F].

## 5. Leaner ways that exist

| Way | Saves |
|---|---|
| `--profile prototype` (the run's build mode must match) | the second, release set of units |
| `--facet model` (the default) | transpile, `wasm-opt` (2.5 GB memory on m07 [F], so also swap), probe, publication, native transpiler |
| `--published-emitter` (prototype only) | building the emitter |
| `--snapshot-root` | one capture; little disk, since cuts are clones |
| describe from a finished publication | no such command; `iterate` does not write the committed pair |

## 6. Proposals (all numbers [G] from the 5.9 / 3.2 GB estimate)

1. **Describe with `--profile prototype`** where prototype is already built: about 3–6 GB less per run. No code. Risk low: prove equality once with `profile-independence`.
2. **Leave out `--facet browser`** unless the modules are wanted: about 0.5–1 GB and much memory. No code. No risk to the description.
3. **Make 1 and 2 the rule in code:** `describe` refuses or warns on `release` and names the lean call (`componentsDescribePlanV1`). Same saving, for everybody. Small change; risk: somebody relies on the refresh of shipped bytes.
4. **Give the idle compiler image back** with the other images: returns slack after runs, not per run. Image sizes are 4.4–13.8 GB [F]; the slack in them is unknown. Medium effort and risk.

## 7. On m07 or m20 now, if the disk gets critical

Records: m07 free 16.3 GB (05:52), 19.9 (06:24), 27.0 (06:27), so it came back by itself for now. m20 11.7 (05:43), 8.7 (06:28): the one to watch. Image at 05:43–05:52: m07 13.8 GB, m20 11.8 GB. `describe` ran on both; how much of the loss is its own is **not shown**.

- End nothing, delete nothing in `~/.l`, the image or `.cache`.
- Start no further build or describe there; let the running one finish.
- The person at the machine may free their own things: m20 `/private/tmp` (16.1 GB, contains `wfc-build-cs.sparseimage` 11.6 GB, **maybe in use by the wfc work, check first**) and `~/.cache` (77.6 GB, a question already open with the user); m07 `~/Downloads` 3.6 GB, temp folder 4.8 GB (contents unknown) [F].
- Ours and rebuildable: the content store `~/.cache/semio`, 9.2 GB (m20) and 10.4 GB (m07), removed only on request through the collector [F].

## Not checked

Size of one real run (no run record on the hub, none measured); the size of the image now and its capacity; how much of it is slack; the stage cache and the collector; whether the component crates themselves are cached in this path; how a direct `bun` call sets the build mode; Linux and Windows.
