# Worker status: deferred start merged into the life unit (a45311, 22.12)

`M/🤝️shared-worktree/👷️worker-status`. TypeScript, JSON and one Python oracle; no service was installed, started or touched (tests use fake ports).

## Where the two came from
- Base `cb12bded8d0` (20.12). Deferred start: `d9a463a0f42` (21.12 00:17). `f7277870b18` = HEAD (22.12 03:05).
- The tree held the life-unit work written from a copy without the deferred start: no `WorkerStatusInstallReadinessV1`, no `--defer-ready`, `🧪️provisioning-cli.test.ts` gone, and a life test that asserted `install --defer-ready` is refused.

## What the deferred start guarantees
1. The install returns once launchd/systemd **accepted** the start; it never polls the new service for its identity (`--no-block` on Linux, no `kickstart` on macOS).
2. The result is `pending` (never "installed"); the CLI adds `activation: pending|staged`, never `ready`.
3. An unchanged pair that does not run outdated code is only asked to start: nothing is drained, stopped or swapped.
4. A refused start is `failed`; after a swap the previous pair is put back and its start requested (`restored`).
5. macOS: if the previous job is still loaded after the drain, nothing is placed.
6. `--defer-ready` only on macOS/Linux and only as the single option (else exit 2 before any port is touched); an already aborted signal does nothing.

## What the life unit work guarantees
1. Host readiness and host preflight fail fast and touch nothing (`host-missing`, `host-not-applicable`, `host-not-executable`, `host-not-first`, `consent-pending`).
2. A changed or outdated service first **proves** the new program chain under its own label, bounded by `lifeMilliseconds`, with progress and cancellation.
3. No sign of life: the running service is not drained or stopped (`consent-pending` on macOS with the probe kept, `start-hung` on Linux, else `failed`); reported once per episode, no reinstall loop.
4. A silent or cancelled start after the swap puts the previous pair back.

## The one version
`installWorkerStatusV1(ports, definition, language, signal?, readiness = "wait")` on both platforms.
- `wait` is the life-unit behavior, unchanged.
- `defer` keeps every life-unit protection and drops only the wait for the **readiness** of the new service:
  preflight → unchanged answering service: `unchanged` → unchanged pair, idle or current: ask to load, `pending`/`failed` (no probe, because nothing is replaced) → otherwise probe → drain/stop → swap → ask to load: `pending`, or previous pair back and requested.
- Cancelled after the drain: the previous pair is put back, its start requested, then the abort is rethrown.
- A `pending` outcome drops a held life probe and clears the episode, as a successful `wait` does.

## Decision to know about
The probe is a wait (up to `lifeMilliseconds`) and `defer` still performs it for a changed or new service. The deferred start promised not to wait for *readiness*; the life unit promises never to take down a working service for one that gives no sign of life. Both hold. Dropping the probe in `defer` would have made `--defer-ready`, the unattended path, the only one able to repeat the 21.12 outage on g1-m18.

## Cases
- `🧪️deferred.json` + schema (ajv) + `🧪️deferred.py` (independent decision): 11 situations, run against launchd and systemd fakes.
- Cancellation after the drain, both platforms.
- `🧪️provisioning-cli.test.ts` is back (its systemd fake now plays the life unit).
- `🧪️life.test.ts`/`🧪️lifecycle.test.ts`: `--defer-ready` is no longer in the refused options; `--wait`, `--defer-ready=false` and a doubled flag are.
- `🧬️service.json#/$defs/action` has `pending`.

## Not done here
- Windows has no deferred start (it had none before).
- Nothing was run against a real launchd or systemd.
