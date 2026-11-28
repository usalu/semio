ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/serve-claim/stage (gate check pending (train): typecheck never completed on a worker; no land order constraint)

# serve-claim: dev servers that cannot go stale (side session, ticket 26/11/28 PRIVATE-DEV-SERVERS-AND-STURDY-JOURNEYS-PER-AGENT)

Stage: `/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/serve-claim/stage` (stage.json with bases, 7 checked-out files + 1 new). No live file was edited.

## What changes
- **Holder record = the H181 / process identity rule.** The serve instance lease names its holder `{pid, startMs}` (schema `Holder`, same shape as `semio:process:identity:v1`) instead of a bare pid, judged by `processHolderAliveV1` from `🏃️process/🔖️identity`. A gone holder or a reused pid (same pid, other creation time) frees the lease. No own liveness rule was added.
- **Exclusive port claim.** `🔌️ports/<port>.json` under the products browser root (machine-wide, both profiles) holds `{version, port, owner, variant, profile, holder}`, created whole-or-not via write-beside + hard link (`EEXIST` = taken). `reserveServeInstancePortV1`: a requested `S_OS_PORT` is claimed or refused in en/de naming the live holder (owner, variant, pid, start); a port bound by a process without a claim is refused and leaves no claim; OS-chosen ports are claimed until one is free of a live claim (16 attempts). A dead holder's claim is reclaimed. ServeScript reserves the port before the lease, releases both on exit.
- **Served-build record.** The instance activation receipt is the record; `servedBuildV1` gives the components sorted by plugin id with their source digests and the SHA-256 of `[[pluginId, sourceContentSha256|null], …]`. Staging now also restages when only the source digest changed, so the record never lags what is served.
- **Probe before trust.** `probeServeInstanceV1` → `absent | holder-dead | starting | port-unclaimed | unrecorded | stale | trusted` (pure rule `serveInstanceVerdictV1`, worst first, with the differing components) plus en/de text. `journeys` probes: restages a live instance, waits for a starting one, starts its own otherwise, and refuses to run unless the final probe is `trusted`.

## Files
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🪪️instance/` 🟦️.ts, 🧬️schema/🔣️.json, 📖️texts/🔣️.json (new), 🧪️tests/🟦️.ts, 🧪️tests/🐍️.py, 🧪️tests/🧫️fixtures/🔣️.json
- `…/🧑‍💻dev/♻️activation/🌐️serve/🟦️.ts`, `…/🧑‍💻dev/🧪️testing/🧭️journeys/🏃️execution/🟦️.ts`

Land order: none required (no stage in landing-queue.md touches these files). Area: products/dev (not slot-bound).

## Proof
- Python oracle over the new vectors (lease + port-claim admission with $ref, served-build digests, 11-row probe verdict table): `{"failures": []}` (a 50 ms script; the only thing run on the coordinator).
- **Proven on worker g1-m10 (tests):** the production land overlay (live + this stage) was built on the worker and `bun test` ran `🪪️instance/🧪️tests/🟦️.ts` inside it, so the schema, fixture and oracle paths match the live layout. Exit 0 in 41.6 s at level `short`: Python oracle, Ajv 2020 admission of leases and port claims, served-build digests, the probe verdict table, lease/reused-pid laws, exclusive port claim laws, OS-port skip, and the on-disk probe law (absent → starting → port-unclaimed → unrecorded → trusted → stale → trusted after restage → holder-dead).
- **Not proven:** typecheck. The first worker run (g1-m15) combined typecheck and tests and the test-file runner stopped it at its 3072 MB ceiling for undeclared files; I did not raise a budget. The train's gate typecheck must cover `🌐️serve/🟦️.ts` and `🧭️journeys/🏃️execution/🟦️.ts`, which no test exercises. The `long`-level live law (two Vite servers + Chromium) was not run on the new code.
- Proof scripts: `T/🧰️scripts/serve-claim/make-proof.py` (`typecheck|tests` mode) and `offload-proof.ts` (40 min per file). The proof folder and generated output are deleted.
