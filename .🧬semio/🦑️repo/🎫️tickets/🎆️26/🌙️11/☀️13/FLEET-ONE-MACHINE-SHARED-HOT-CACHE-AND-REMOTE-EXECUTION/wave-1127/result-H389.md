ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H389/stage (STAGED, check pending: the lander checks it; supersedes the stale SP/serve-claim/stage, which this stage contains rebased on live; land order: none, no other stage in landing-queue.md touches these files)

# Result H389: leased dev server per agent (wave 8, 11/30)

## Finding
Live already gives every agent its own serve instance (own port, receipt, module root; `🪪️instance`). Still open when I started:
- the side-session stage SP/serve-claim/stage (exclusive port claim registry, pid+creation-time holders, served-build probe) was never landed and its bases are stale (live moved: async/abortable staging landed);
- nothing refused a stop/restart of another agent's server, nothing ended a lease when its agent ended (a killed agent left server, lease and port), the shared heavy services had no reference count, and no command listed, released or reaped leases.

## What the stage does
1. serve-claim rebased on live (3-way merge, conflicts resolved by hand): holder = {pid, startMs} via the process identity rule, exclusive machine-wide port claims (`🔌️ports/<port>.json`, the port lease registry; a requested `S_OS_PORT` held by a live agent is refused in en/de naming the holder), served-build record and probe verdicts, probe-before-trust in journeys.
2. `♻️activation/🛑️custody` (new): pure restart rule (own | foreign | gone); `stopServeInstancesV1`: the owner's live instance is terminated (SIGTERM, grace 5 s, SIGKILL, identity checked before each signal, a reused pid is never signalled) and its lease, port claim and service references are cleared; a restart/release of another agent's live instance is refused in English and German naming owner, pid, start time, origin and the command to start one's own, before any signal; a dead holder's lease may be cleared by anyone. `reapServeInstancesV1`: clears dead leases and dead port claims, stops instances whose agent session ended (`serveOwnerGoneV1`: session record "gone", or vanished from a registry that holds sessions; an empty registry or a non-session owner never counts). `watchServeOwnerV1`: a running server stops itself when its owner session ends.
3. `♻️activation/🧮️services` (new): one reference per live instance holder per shared service (`built-modules.<profile>`, `local-hub`), first/last use, dead holders never count and are pruned.
4. `dev serve status|restart|release|reap [variant] [prototype|release] [--owner <agent>]` (`repo ./📜️script.ts dev serve …`), bilingual (SEMIO_LANGUAGE/locale; when none resolves both languages are printed).
5. ServeScript wiring: reap before claiming, acquire/release service references, owner watch, release on exit.
Shared read-only built artifacts are content-addressed already (instance staging clones module directories by artifact digest and restages only changed digests); unchanged.

## Tests (language-agnostic fixtures + independent oracles)
- `🛑️custody/🧪️tests`: fixture tables (restart verdicts, stop signal sequences) checked against a Python oracle; two-agent law (alpha restarts its own server: beta's lease, port claim, modules and receipt are byte-identical, alpha's port and lease are free, only alpha was signalled); foreign restart refused with holder named in both languages, zero signals, nothing changed; release without variant; dead-lease clearing; reaper; owner watch; session-registry liveness; CLI output in de/en/both. Every test uses its own temporary workspace, so no real lease is read or cleared.
- `🧮️services/🧪️tests`: closed sequences (first/last, shared, dead holder, repeated acquire) against a Python model; reference admission against Ajv 2020 and the Python rules.
- `🪪️instance/🧪️tests`: serve-claim vectors (lease/port-claim admission, served-build digests, 11-row verdict table) as in the side session.

## Proof
One `repo land check` ran (14:25-15:05, local fallback, no fleet worker: cas 507): custody tests 11/11 pass, instance tests 12 pass, journeys tests 15 pass, suite-law/limits/dangling-imports passed. It was refused for (1) one typecheck error, TS2769 in instance tests line 58 (fixture verdict typed string): FIXED in the stage afterwards by a cast; (2) services test 'listing shows only used services' saw services of earlier tests in a shared workspace: FIXED (fresh temp workspace per test); (3) two dev/birth tests (engine deliveries: hub puzzle script absent in the overlay; native root retry: 60 s timeout under load) reported as 'caused by this stage' although the stage touches only dev/🟦️.ts (a new serve route): not reproduced, suspected overlay/load artifact, unverified. The re-check after the fixes never ran (land slots full, then the 15:40 stop rule). Nothing ran on a real serve process or a browser.

## Open
- the shared-service counts are shown by `dev serve status`; no cleanup/gc consumer reads them yet (nothing prunes the shared build under a live reference today).
- the restart rule guards `dev serve`; the Play serve supervisor's `serve-restart.request` file and the fixed catalog ports are outside it.
