# 🛣️ Hosted Norm acceptance: plan (2026-12-22)

Not started. It starts on the coordinator's word, once the 15 norms compile.

## 1. Hub lock

- Missing: one package, `semio-s-artifact-raster-raster-selection` 0.1.0 (manifest created 09:00 CET), and one dependency line in `semio-s-artifact-raster-raster-model`. No external version changes; 16 added lines.
- The earlier gaps (remodel at 06:18, DIN V 18599 registry at 08:54) were already in the lock.
- Method: a mirror of all local manifests with empty sources in the scratchpad (no links), resolved with `cargo metadata --offline`. Cargo reported `Locking 1 package` and `Adding semio-s-artifact-raster-raster-selection`.
- Live: installed about 09:16 CET while no Hub build ran. Proof by `metadata --offline --locked`: exit 0, run `20261222T081615819Z-71760-geuueb`.
- 09:39 CET: another writer added a second, identical `[[package]]` block for `semio-s-artifact-raster-raster-selection`. I removed the duplicate (no Hub build running) and proved it again: exit 0, run `20261222T085105151Z-81221-nfihii`. Whoever writes the Hub lock should do so through cargo, and one writer at a time.
- Three path packages absent from the lock are correct to be absent (optional or dev-only dependencies of non-members): `semio-ui-contract-typegen`, `semio-framework-value-testing-presence-retirement`, `semio-plugin-interpreter-fixtures`.
- The lock goes stale again with every new crate. Recheck it immediately before the run.

## 2. Scripts and scenarios against today's norms

Read by reasoning and a literal/trace cross-check. No browser case has ever run.

Updated:
- `🧪️tests/🟦️pv.ts`: after removing the PV evidence the report no longer says "No monthly PV evidence was supplied." and has no month rows. The demo keeps 18 m² PV, so the test now opens the row `PV production evidence` and expects "The PV area is recorded without monthly module-plane evidence." (both languages).
- `🧪️tests/🟦️overview.ts`: realisation `out-of-scope` (EN 1991) added with its two labels.
- Earlier today, still unexecuted: `🟦️selection.ts` (`2,5`), `🟦️overview.ts` (Table 3 heading).

No change needed:
- EN 1997 slope 4 m: no scenario reads demo values.
- Mutation kinds (EN 1998, EN 1990, EN 1997, VDI 3805): no scenario names a mutation kind.
- `unverifiedBasis`: the EN 1992 remedy `passPattern` accepts it; DIN 16798 already expects it for infiltration and steady reference.
- ISO 16757 IFC/STEP buttons: `🟦️ifc-geometry.ts` already downloads both.
- Spec-trace rows, design-case links, example ids, button labels: match.
- Python verdict oracle: 37 verdicts, 12 remedy verdicts, 0 mismatches.

Not verifiable without a served page: the `shared` allow-lists of untranslated texts (`Sand`, `Silo`, `Tank`, `Zone 2`, `Wind`, `in water DN 50`) against changed demos.

Static (unserved) suite: **not run to a result**. `repo test-file` on the suite waited about 10 min for capacity, then stayed in "checking managed tools chromium" for over 15 min; I stopped it. The edits of this pass are therefore unexecuted.

## 3. Coverage of the five features

y = asserted by a browser case, - = not asserted.

| Route | open | edit | infer | export | undo |
|---|---|---|---|---|---|
| din4108 | y | y (add design case) | y | - | - |
| din16798 | y | y | y | - | - |
| din18599 | y | y | y | - | - |
| en1990 | y | - | - | - | - |
| en1991 | y | - | - | - | - |
| en1992 | y | y (remedy) | y | - | y |
| en1993 | y | y (add design case) | - | - | - |
| en1994 | y | - | - | - | - |
| en1995 | y | - | - | - | - |
| en1996 | y | - | - | - | - |
| en1997 | y | - | - | - | - |
| en1998 | y | y (add design case) | - | - | - |
| en1999 | y | - | - | - | - |
| iso16757 | y | y | y | y | y |
| vdi3805 | y | - | - | - | - |

Gaps: edit 8 routes, infer 10, export 14, undo 13. Only ISO 16757 covers all five. A green run therefore does not prove the goal "end to end" for 14 standards. The missing cases fit one table-driven test (per route: one field edit, the changed check value, undo, export download), with rows in `🧫️fixtures`.

## 4. Estimates and order

Measured (runs 8 to 12):

| Step | Time | Memory |
|---|---|---|
| capacity wait | 15 to 25 min (921 s in run 11) | floor 2457 MB; needs 2304 MB spare |
| source snapshot | about 40 s (about 195k files) | small |
| graph planning | 10 to over 25 min, never finished in run 12 | worker 4.5 GB; CLI 5.3 GB and graph service 5.0 GB (possibly the same memory) |
| acceptance grant | - | 2.3 to 7 GB |

Unmeasured (never reached): release component and WASM builds, Play bundle, publication, browser cases. Ceiling per route case is 20 min (`TIMEOUT`), the EN 1992 remedy the same; no measured typical value exists. No total can be given honestly; run 12 spent about 66 min without leaving planning.

This Mac: 16 GB, 10 CPUs, 21 GB free disk (90 % used). Disk is a risk for release builds.

Order:
1. All 15 norms compile and every norm agent and cargo check has ended. Nothing else heavy runs.
2. Recheck the Hub lock (`metadata --offline --locked`, root and Hub).
3. Unserved suite: `repo test-file "✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️.ts"`.
4. Stop idle memory holders through their owners (the long-running `dev mcp stdio os` lease; the graph service restarts so it sees the snapshot variables).
5. Run with the heap diagnostic:

```
mkdir -p "$T/🗑️generated"
export SEMIO_SLICE_HEAP_SNAPSHOT_MB=3072
export SEMIO_SLICE_HEAP_SNAPSHOT_DIR="$T/🗑️generated"
repo --tool=semio --workers=off run @semio-tech/semio-tech-play:accept-release-norms --configuration=release --parallel=1 > "$T/🗑️generated/hostedA-run13.log" 2>&1
```

`$T` is this ticket folder. A service that is already running does not inherit the variables; then write `slice-heap.json` with `{"directory":"<$T>/🗑️generated","thresholdMegabytes":3072}` into `$TMPDIR/semio-repo/<uid>/` and remove it after the run. One summary `slice-heap-<pid>-<ms>.json` is written on the first crossing.

6. On failure, rerun single routes with `NORM_ROUTE_IDS` through the standalone Play release browser test (`🔨️modules/🧪️e2e`), which reuses the published release; the release acceptance itself ignores the variable.

## Release memory per step (read 22 December, nothing run)

Verdict: not ruled out on this Mac. The `wasm-opt` blow-up is fixed; the open risk is the component link and the transpiler, which need a quiet host (peak plus the 2,457 MB floor) or a fleet worker.

### Peaks on record

`estimates.json` (`~/Library/Caches/semio/host-capacity/`) holds no release stage or release component link. It holds only the whole run `accept-release-norms`: samples up to 6,554 MB. Build telemetry holds no norm hub unit. So everything per component comes from ticket notes.

| Component | Cargo link | Transpile | Optimize (core size) | Source |
|---|---|---|---|---|
| norm (base) | release not on record (prototype 2.70 GiB) | 5,133 MB grant | core in 216-290 MiB range: streamed strip | `base-render-and-rust-cache-followup-2026-12-12.md`, `carve-en1997-mutations-energy-hub-2026-11-29.md`, `norm-progress-and-development-speed-2026-12-02.md` |
| norm-eurocode | 7,739 MiB (may predate LTO off; not re-measured) | 5,193 MB estimate, completed | same range: streamed strip | `norm-progress-and-development-speed-2026-12-02.md`, `codex-verification-late-2026-12-09.md` |
| norm-eurocode-materials | 5,767 MiB | not on record | 227 MiB: streamed strip | `norm-progress-and-development-speed-2026-12-02.md`, `materials-core-sections-2026-12-09.md` |
| norm-eurocode-structural | 3,352 MiB (one compiler thread; unit peak, not clearly the link) | not on record | same range: streamed strip | `dec3-one-thread-fleet-admission.md` |
| norm-energy | 1.56 GiB (LTO off) | not on record | about 126 MiB (`-Oz`), or 274 MiB in another cut (strip) | `preview-and-energy-release-2026-12-04.md`, `norm-progress-and-development-speed-2026-12-02.md` |

- `-Oz` runs only on cores up to 128 MiB (`wasm-release-optimizer.md`). The Materials figure above 9,800 MiB was `-Oz` on 227 MiB and cannot recur. Larger cores go through `stripCoreMetadataV1`, which reads in chunks. The 3.49 GB figure for metadata stripping was Binaryen, not this code.
- Worst `-Oz` cold estimate: 768 + 32 x 128 = 4,864 MB.
- Module probe (node) and the Play bundle: no per-step peak on record.

### Fleet

- Default `SEMIO_OFFLOAD=distribute`. `never` disables it, and `SEMIO_UNIT_CACHE_REMOTE=off` or `SEMIO_STAGE_CACHE_REMOTE=off` also disables stage offload. The final command in this plan sets none of these; `--workers=off` concerns local task processes, not the fleet.
- Offloadable stages: transpile, `wasm-opt`, module probe (`node`). A fleet cache miss tries the worker first and takes no local stage memory; any decline falls back once to local. Metadata strip and bundle stay local.
- Cargo component passes can take fleet slots (`distribute`) or linked finals (`finals`), matched by exact toolchain, target and linker. Local side keeps the driver grant (about 2,048 MB) plus about 512 MB per fleet pass (`materials-fleet-final-audit.md`).
- Placement peaks for commands are fixed: `wasm-opt` 2,048, node 2,048, transpile 4,096 MB. The stage does not pass its own forecast, so a 4,864 MB `-Oz` or a 5,193 MB transpile can be placed on a worker with too little room.

### Workers

`repo fleet status` hosts: 23 entries; 16 GB Macs for most (ready or busy at the time: m02, m03, m07, m08, m11, m13, m14, m15, m18, m20, with about 7-8.5 GB free on those sampled), `g1-server` 32 GB (Mac, busy), `g1-m05` 64 GB Windows (offline), `g1-m04` Linux 16 GB (stale). Command tools are pinned by binary digest, so a Mac requester cannot use the Windows worker. The `semio-command-*` properties are not visible in the status output; not verified. A link near 7.7 GB fits only an idle 16 GB worker or `g1-server`.

### Smallest clean change (proposal, not applied)

Nothing blocks by construction, so none is required before a first release attempt on a quiet Mac with offload left on. If a stage is refused:
1. Pass the stage forecast (`stageMemoryBytesV1`) as `peakMegabytes` into `offloadCommandV1` for `wasm-opt` and transpile, so placement matches the need.
2. Record stage peaks in the unit ledger, so forecasts stop being cold estimates.
3. Only if the eurocode link still exceeds the host: carve its final as planned for the other hubs.

### Note

Release engine packages (surface, editor, node graph) already exist under `.cache/b/p/m/browser/release/wasm-packages/` (20-21 December). Whether they match today's sources is not checked.

## Local fallback: what this Mac may never free

A stage or link that finds no fitting worker runs here under admission: it needs its peak plus the 2,457 MB floor to be available. This Mac has 16,384 MB; the local scheduler books at most 13,927 MB.

| Step | Peak on record | Available memory needed | Judgement |
|---|---|---|---|
| Eurocode component link | 7,739 MiB (`norm-progress-and-development-speed-2026-12-02.md`, may predate LTO off) | about 10,200 MB | at risk: above anything sampled today (at most 8,969 MB with agents running) |
| Materials component link | 5,767 MiB (same file) | about 8,200 MB | needs a quiet Mac |
| Cold wasm link without a record | declared 6,144 MB | about 8,600 MB | needs a quiet Mac |
| Transpile eurocode, base | 5,193 MB, 5,133 MB | about 7,600 MB | needs a quiet Mac |
| `-Oz` on a core of 128 MiB | 4,864 MB, estimate | about 7,300 MB | needs a quiet Mac |
| Any link placed again after a worker killed it | twice the placed figure (12,288 MB from 6,144) | about 14,700 MB | never on this Mac |

No recorded peak is above what the machine could free with everything else closed, but that upper figure is not measured. Before the release build: `repo fleet status --section=hosts` must show `g1-server` with fresh data, headroom and at least 10 GB available (at 11:30 on 22 December: 32 GB, 16.7 GB available, load 74, 2 of 8 actions). `repo fleet why-not-ready` does not list it as a worker under that name.
