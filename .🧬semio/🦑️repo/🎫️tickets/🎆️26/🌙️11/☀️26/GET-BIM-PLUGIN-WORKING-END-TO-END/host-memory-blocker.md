# Host Memory Blocker on g1-m15 (2026-12-14)

## Finding
- `fseventsd` (root, pid 29553, up 6 days) leaks: 1.9–3.3 GB resident, plus the bulk of **8.1 GB compressor** and **34.4 GB swap** (swap free 0.46 GB). All processes together hold only ~4.5 GB resident.
- The capacity gate therefore sees ~13 GB "held by other applications" and refuses every native build above the light lane: `cargo needs at least 2112 MB ... could give out only 0 MB above its 3276 MB floor ... waiting longer cannot help`.
- The six semio cache images already carry `.fseventsd/no_log`; the growth comes from the system Data volume (live replica churn of the shared worktree), which only root can exclude.
- Fleet offload is unavailable: all 8 workers offline/silent (`repo fleet status`), mesh `shell` verb disabled.

## Effect on BIM end-to-end
- BIM io/ifc `cargo test`: refused (needs 2112 MB per job).
- Playground `boot-components` (BIM wasm component + descriptor emitter): compiles until the warden cancels it.

## Remedy (needs the machine owner once)
```
sudo killall fseventsd
```
(launchd restarts it immediately; frees compressor + swap). A durable option is a sudoers rule for the warden's designed remedy `sudo -n killall fseventsd` (see memory note `g1-m15-fseventsd-runaway`).

## Work continuing meanwhile
- Per-stage capacity grants for the playground (`playground-stage-isolation.md`), so a recovered host serves the playground without exceeding the resident grant.
