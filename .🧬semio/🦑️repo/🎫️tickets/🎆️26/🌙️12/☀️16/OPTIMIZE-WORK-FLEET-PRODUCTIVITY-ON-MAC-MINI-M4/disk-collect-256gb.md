# Disk collect on 256 GB workers (g1-m02)

## Causes (from `repo fleet mesh call g1-m02 collect --json` and its `collect.jsonl`)
1. `build-outputs 47.8 GiB (build-output-held)` is one file (`files: 1`): `.🧬semio/…/☀️05/GET-PROCEDURAL-3D-WORKING-END-TO-END/🗑️generated/procedural-case-sensitive.sparseimage`, 48 943 MiB allocated, a case-sensitive scratch volume of an old ticket. `build-output-held` is only the blocked label of tier 7 (any output that stayed); the kept reason in the log is `young`: no lease, no holder. A mounted disk image rewrites its own file all the time, so its write time is always inside the 12 h (below the floor 30 min) age and it can never become old while it is mounted. The `held` check (lsof of the image file) could not help either: the disk image helper holds every mounted image.
2. `~/semio-g1-m02-setup` (10.7 GB, 71 files) is no category of the plan. The provisioning script never creates that name (it makes `/var/tmp/semio-bootstrap.*`, `semio-store.*`, `semio-overlay.*` with traps); it is the operator's staging folder for the bootstrap archive, so only the exact name for this machine's own origin is matched.
3. `user-cache 8.4 GB` is `~/.cache/semio`; its big part `cas` is the host store (`SEMIO_CAS_ROOT`, unit-spools registrations inside) with its own garbage collection, so it is not emptied here. The other `~/.cache` content of the census (9.7 GB) is census-only because nothing declared it; the third-party tool caches below are now declared.

## Fix
- Mesh gate `build-outputs` (`🕸️mesh/🧹️build-outputs/🟨️.mjs`, schema `Policy.disk.buildOutputs`): new kind `image` (`imageNames`: `*.sparseimage`, `*.sparsebundle`, `*.dmg`, `*.asif`). A mounted image is judged by holders only: below the floor `ports.release` (new `meshOutputImagePortsV1`, `hdiutil info` through the detach port and `meshReleaseImageV1`) does a plain, never forced detach when no process has a file open on the volume, then removes the image; a busy volume keeps it (`attached` with the holder in `error`), above the floor it stays; an unknown state keeps it (`attachment-unknown`). Unmounted images keep the age and holder rules.
- Per-host budget: `budgetBytes` 24 GiB and `budgetAgeMilliseconds` 10 min. Below the floor (`pressure`) the newest outputs up to the budget keep the full age; older outputs beyond it need only 10 min of quiet, least recently used first; still never removed when held, tracked, replicated, a link or unknown.
- Tier 10 `replica-leftovers` (`🚨️emergency/🧽️reclaim/🟨️.mjs`, `Policy.disk.emergency.setup`): `<home>/semio-<origin>-setup` for the origin in `.cache/f/machine.json` (the machine has joined), real directory, no `.git`, no holder, nothing written for 3 days; rows `mesh.emergency-setup-*` in EN and DE.
- Closed list of tool caches: `pip-home`, `uv`, `puppeteer`, `playwright` below `~/.cache` (idle 30 min, no holder).

## Tests (bun)
- build-outputs: 11 pass (new: image scenarios and budget scenarios as language-agnostic vectors; hdiutil is the third-party oracle on macOS: attached, busy volume keeps it, free volume detaches).
- reclaim: 20 pass (new: setup vectors, played by the TypeScript test and the Python oracle).
- whole mesh directory: 47 pass. fleet-collect `stale-daemon.test.ts` fails on a missing export that is unrelated.
- The gate on g1-m02 runs adopted code: the change reaches it with the next adoption of the code seal.
