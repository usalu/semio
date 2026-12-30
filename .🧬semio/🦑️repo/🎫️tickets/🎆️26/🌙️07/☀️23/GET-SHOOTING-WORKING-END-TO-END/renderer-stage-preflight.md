# Renderer stage preflight

The prior accepted source cut is still present at `/Users/ueli/.l/3f08/c/fc995e2cba31`. Its snapshot inventory SHA-256 is `fc995e2cba31b22eb9d72ae3f01f274ce5c6353520d8947371502e97a1a82d9b`; the existing snapshot validator accepted it. The physical Pages checkout receipt is `a463829170d3f5abfbf79b988a19f95ba59782db5b606796949e0a9d6114a673`. The stock stage script instead hard-codes an older receipt and cannot safely stage against this checkout unchanged.

The requested renderer sources under `🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports` differ from this snapshot. Their observed live SHA-256 values are:

- `🟦️.tsx`: `85b2096e74d4221ef8237bca4587c0d7acfd52e289c9d6de1ad5d8c1eeab4d33`
- `🖼️raster/🟦️.ts`: `b83b61500645a165c305ec33e8fff279c8a7478538d4fff60cb3a39d4cccf464`
- `🖋️drawing/🟦️.ts`: `903cfa0b40a1f83e8cfa7d5f34b50916f80472d557bc7a5fc8768668616448ed`
- `✂️section-cut/🟦️.ts`: `02c5caf9537eb7c75ae0e8461c893cf3c4046af36ae683b13c7aa4f786f4e94e`

These are observations, not a completed stage or acceptance. The old stage accepts one patched source, already used for the accepted handover correction; it does not support a multi-file renderer cohort. A fresh live snapshot would also capture concurrent unrelated changes. A multi-file source overlay must bind every original and resulting source, validate runtime imports against the actual frozen build copy, retain the accepted handover correction, bind the resulting stage receipt, and run browser acceptance before installation. The existing native core may be reused only for this interim renderer-only cohort; the subsequent B-rep work needs a fresh verified native component and paired converter. No Pages checkout changes were made.

## Overlay and stage

The ticket staging tools now accept a version 2 multi-file overlay with exact base and result hashes, unique targets, unique replacements, and a pinned manifest digest. The stage also scans imports from the patched frozen tree before publishing the candidate. The original single-file format remains usable by existing ticket runners. The focused overlay law passed after first reproducing its absence. The existing stage/native law suite passed 19 tests. Ajv validated the five-target overlay schema and an independent JavaScript replay reproduced each result digest.

The non-promoting stage run `20261230T040123419Z-42149-mvsnow` verified the physical checkout receipt (1,515 files, 173,671,061 bytes), the existing optimized core and browser release receipt, and all 82 source paths. It applied the handover correction and four renderer files to the frozen build copy. The stage is awaiting managed local capacity before bundling; fleet status found no eligible remote worker. The capacity blocker is `g1-m21-745`. No candidate receipt or browser acceptance exists yet, and no Pages checkout files were changed.

The first attempt was cancelled while waiting for bundling: the usual random output directory would make an existing asset path 259 UTF-16 units. Replacement run `20261230T040510412Z-53828-lw1gwc` uses the short ticket paths `🗑️generated/r` and `🗑️generated/p`; the longest corresponding installed-baseline path is 248 UTF-16 units. It is subject to the same gates and remains non-promoting.

After `🗑️generated/renderer-stage.json` and `🗑️generated/p/.semio-site.json` exist, run `repo --language=en tools exec --light python3 -- -B <ticket>/accept-renderer-cohort.py`. The runner checks the immutable checkpoint, snapshot, overlay and receipt, then runs the geometry and layer-opacity cases against receipt-verified responses and the existing full non-promoting browser acceptance. It repeats source and receipt verification afterward. It does not install. The stage process is command session 95041, run `20261230T040510412Z-53828-lw1gwc`; do not launch acceptance before successful stage completion.

The initial acceptance watcher ran in command session `29299` with `--stage-status .cache/f/runs/20261230T040510412Z-53828-lw1gwc/run.json`. It refuses a nonzero producer outcome and checks the emitted checkpoint before running layer-opacity, geometry, and the normal browser phases. No candidate or receipt is available yet.

The initial watcher was stopped before staging completed and superseded by session `89053`, which includes the authorized gated installation. Do not duplicate the active watcher. If it terminates before acceptance, restart from the repository root with:

```sh
repo --language=en tools exec --light python3 -- -B '/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-SHOOTING-WORKING-END-TO-END/accept-renderer-cohort.py' --stage-status '.cache/f/runs/20261230T040510412Z-53828-lw1gwc/run.json' --install
```

The stage checkpoint is `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-SHOOTING-WORKING-END-TO-END/🗑️generated/renderer-stage.json`; the candidate receipt, once emitted, is `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-SHOOTING-WORKING-END-TO-END/🗑️generated/p/.semio-site.json`. These paths are pending until stage success.

The supervised runner executes the existing installer only after both renderer cases and full browser acceptance succeed for the same pinned candidate. The installer preserves its receipt, journey/DXF, core, checkout ownership, protected-file, Pages-entry, dry-run and post-install checks. A rollback candidate in `🗑️generated/b` was copied from the exact physical `a463…` checkout and passed the independent receipt inventory check (1,515 files; 173,671,061 bytes). The transition tests passed both refusal paths and the successful argument/receipt binding. Session `89053` is the current watcher; no installation has yet occurred.

The installer now distinguishes a verified renderer-only checkpoint from a fresh native-core stage. The reuse path validates the physical installed checkout and its rollback copy, reconstructs the exact pinned core from both prior and candidate packages, and requires identical packed manifests. Browser product receipt verification still runs; fresh-core releases still require the live native-source roster. Two retained-core guard laws and the 19 existing stage/native laws passed. The rollback copy independently reconstructed 99,341,477 bytes with SHA-256 `826cf9f5ca744bf6164ac88f5f6826efad189d5682fe3d2ae27fd697e6dea23b`.

Independent `fflate` streaming core reconstruction is queued as `20261230T042051493Z-4088-qkuh71` (session 51831). It has not yet run because host recovery is holding all new work. The original Python reconstruction has passed.

## Producer retry

Run `20261230T040510412Z-53828-lw1gwc` became terminal with signal 15 and exit 143 after waiting on memory. Its process was absent and neither the candidate receipt nor stage checkpoint existed. The retry uses `stage-renderer-cohort.py --reuse-overlay 15d764bbfa398dfa604141566a7c12770d7392454307c57385371e82dcc36373` and never rebuilds the overlay from the evolved live sources. A wrong digest was refused before staging and the exact existing manifest remained byte-for-byte unchanged.

The new stage is `20261230T043046780Z-43597-g50uct`, session 83822. The physical checkout check, core receipt check and frozen source application passed. As of this update the new run is still queued for its managed reservation. The new acceptance/install watcher is session 91796, explicitly bound to `.cache/f/runs/20261230T043046780Z-43597-g50uct/run.json`. This supersedes both older watcher commands.
