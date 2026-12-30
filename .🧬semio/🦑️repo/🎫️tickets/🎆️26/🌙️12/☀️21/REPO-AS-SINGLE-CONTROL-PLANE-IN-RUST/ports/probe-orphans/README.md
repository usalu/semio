# Import probes without orphans / Importproben ohne Waisen

`probe-orphans.patch` (not applied). It applies after `../sidecar-launcher/minimal-launcher.patch`; without it one hunk (the silent-child helper) fails. `🥾️entry/🟨️.mjs` is a file of the sync chain, so it waits for the chain.

One shared part in the boot program (which imports only system modules): `importProbeV1` / `importProbeProgramV1`. The child guards itself on a thread of its own: it kills itself when the pipe from its parent closes or when its deadline passes, also when the imported module spins. `dryImportV1`, `dryImportRefusalV1` and `probeLiveImportV1` use it. Both `🧬️launcher.ts` helpers refuse to run without their variable or argument. `bootVersionV1` 57 → 58.

Owned commands (`runOwnedCommand`) are unchanged: they start arbitrary tools, which cannot carry a guard; Script processes have their polling owner watch.

Not changed, same pattern elsewhere (parent deadline only): unit-cache seal, nx plugin implementation probe, tool-setup browser probe, owner-records read probe, `sidecarCodeLoadsV1`.

Tests on a copy with both patches: orphan 3/0 (2 fail with the guard removed), dry import 2/0, sealed fallback 12/0, replica sidecars 32/0, silent child 1/0, launcher closure 16/0, boot entry 36/0, boot channel 13/0. Type check: not run yet.

## `probe-orphans-2.patch` (after `probe-orphans.patch`)

The five other probes use one small module, `🔨️modules/🏃️process/🪢️guarded-probe/🟨️.mjs`: the seal boot probe and the nx projection probe (synchronous: `spawnSync` closes a child's standard input at once, so a thread of the parent holds the pipe), the owner-records read probe, the tool-setup browser probe (now over an owned channel) and `sidecarCodeLoadsV1` (the bundler cannot guard itself, so a guarded process runs and kills it). The boot program keeps its one guard line, because its installed set cannot import the module; a test holds the two texts equal.

Tests on the copy: guard 4/0, seal 19/0, import scan 2/0, nx probe 4/0, nx implementation 1/0, admission 13/0, load gate 9/0, replica sidecars 32/0, boot entry 36/0, launcher closure 16/0, sealed fallback 12/0, names 5/5 files. Failing the same way without the patch: tool-setup 26/2, owner records 13/1, sidecar closure 6/1. The browser probe itself was not run (no browser hook test); its channel form was checked with the guarded program.
