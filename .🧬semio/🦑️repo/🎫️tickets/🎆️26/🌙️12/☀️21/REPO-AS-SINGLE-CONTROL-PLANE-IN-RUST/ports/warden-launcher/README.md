# Warden launcher (not applied)

`warden-launcher.patch`: after `sidecar-launcher/minimal-launcher.patch`, `probe-orphans/probe-orphans.patch` and `probe-orphans-2.patch`.

- `⌨️main/🟦️.ts` is a launcher with system imports only; the warden is `⌨️main/🎛️runtime/🟦️.ts`. Live first; if it does not load, the newest sealed snapshot that does, with a line in English and German; without one, exit 75 and the reason in `start.json`.
- One shared choice of a snapshot for both launchers: `🏃️process/🛫️sealed-start`. The sidecar launcher's static closure is now three files.
- The warden runtime is a sealed entry (`entries` in the resilience `SealRolesPolicy`; Rust twin in `🛟️supervisor/🦀️.rs`).
- Worktree and live digest are passed into the runtime and into the recovery, so a warden from a seal hands over only when the live sources change.
- A warden from a seal leaves the disk watermark off (it says so): stale code reclaims nothing. No switch and no default of automatic deletion is touched.
- `ensureHostWardenV1` answers `failed` with a reason when the last start ended or took no lock within 30 s; waits 30 s, then twice as long each time, at most 30 min.
- The gate says once per reason, in both languages, when it goes on without a warden.
- Ensure-lock cases changed: after a start that ended without a lock the next one now waits.

## Checked (copy of the tree, own warden in a temporary folder, `--observe --within`)

- `🧪️tests/🚀️launcher` 12/0, with the case that lets a warden from a seal run 75 s past its code check; with a wrong live digest that case fails. No process left.
- `🔐️ensure-lock` 12/0, `🧬️sources` 3/0, undefined names 12/12, the patch reproduces the tested copy.

## Suites run on the tested copy (23.12., one file at a time)

- 261 warden, gate, host-capacity, sidecar launcher-closure, resilience, seal and attest files, with the never-real warden (scratch capacity directory, mode `observe`).
- The patch caused two reds: two ensure cases in `🛡️warden/🧪️tests/🟦️.ts` expected a second spawn while a start was still pending. The expectations are in the patch now (87/0). One launch is pending per directory, also for another code digest.
- Red with and without the patch: `⛓️growth-loan`, `🔁️current-decision`, `🔒️boot-schema-reads`, resilience (sidecar roles), attest (drift schedule; the retire case fails in some runs), `🦀️cargo-grant`, `💰️funded-plan`.

## Not checked

- No type check. The Rust twin is not compiled.

## When applying

- The running warden sees changed sources and hands over to the new code, as after any edit of its sources. Apply all files in one step.
- The fallback exists only once a seal holds the new entry. A replica daemon built before this patch does not seal it.
