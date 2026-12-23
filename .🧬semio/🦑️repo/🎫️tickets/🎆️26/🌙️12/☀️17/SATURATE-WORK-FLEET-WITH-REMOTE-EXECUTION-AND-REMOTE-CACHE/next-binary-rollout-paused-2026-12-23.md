# Rollout paused (2026-12-23): where it stands, what is missing

**Stands.** `remote-access-stage` and `binary-rollout-stage` (on top of it) are handed to the landing queue; type check of both together 0 errors, their tests pass. Nothing landed as far as I know, nothing released, nothing running of mine. Plan: `next-binary-rollout-2026-12-23.md`.

**Missing for the way back**
- Landing of both stages; Rust twins of remote access not compiled.
- Proof on the hub: `binary-keep`, promote, `binary-rollback`, time it, `binary-unpin`.
- Run `binary-keep` on a machine before it is released, or there is nothing to go back to.
- Linux restart of the daemon is untested; Windows has no way back.

**Missing for the rehearsal**
- Never run on a real Mac: whether the windows appear, and in the host's name, is unproven.
- The local network probe takes the first address the mesh last reached; a silent peer would be reported as `denied` after 4 h.
- It covers only the host; the mesh (`sh`) and worker-status (until reinstalled) start on their own.
- Readiness does not yet show "waiting for a click".

**Missing for the rollout**
- A new green binary (the withdrawn `be2ef157` is excluded once landed); the Rust parts of the others must compile first.
- worker-status reinstall on the hub (may raise a window; user or coordinator).
- Two signers: decision on "host alone answers", then the mesh agent under the host with a fallback.
- Two-builds proof on one worker.

**Waits too:** the self-repair trial on g1-m20. Until armed, the repair code only looks.
