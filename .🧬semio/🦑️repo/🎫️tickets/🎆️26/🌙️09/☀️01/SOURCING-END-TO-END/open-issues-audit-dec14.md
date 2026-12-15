# 🔎️ Open Issues Audit 2026-12-14

Read-only audit of the Dec 10–14 logs in this ticket (Haiku agent, saved by the coordinator).

## Last evidence
- Nov 28 (`🏁️final-summary-2026-11-28.md`): last all-green run on 127.0.0.1:6081 — Core 34/0, Editing 40/0, History 112/0, Surfaces 68/0, en and de.
- Dec 10 (`sourcing-verification-2026-12-10.md`): 15/17 per language on 6082; startup and reconnect failed with HTTP 503 "Extension generation is not committed".
- Dec 11–14: ~30 managed React owners; none reached a browser verdict (module mounts, path length, memory grants, disk, ledger format).

## Still open
- Capacity ledger format 8 vs 9 and missing `replica/🥾️entry/💽️statfs` promotion path (`react-dependency-recovery-dec14.md`).
- Dependencies publisher `binding-changed` stale receipts; dangling `node_modules` links (scoped sync passed 23:05 UTC Dec 13).
- Dec 10 extension 503 "Extension generation is not committed" for beams/windows/slabs (host–guest contract mismatch).
- Overlay mount root-owned → fallback to boot volume.
- Nov 28 leftovers: `semio-plugin-tests-14-2` stalls, unreferenced `GuestRelayLifecycleProbeJob`.

## Acceptance drivers (this folder)
- Serve: `serve-sourcing-native.ts` (6081) / `repo serve start @semio-tech/framework-os-dev:serve-sourcing-react-prototype`; managed: `repo ./📜️script.ts dev playground sourcing react prototype --source-cut`.
- Journeys: `run-all-journeys.sh` → `sourcing-journey.ts`, `journey-editing.ts`, `journey-history.ts`, `journey-surfaces.ts`, `journey-collaboration.ts`, `journey-operations.ts` (env `LANGS`, `STEPS`, `JOURNEY_OUTPUT`).
- Managed gate: `managed-journey-verification.ts`, keeper `sourcing-source-keeper.ts`.

## Feature gaps
- Curation hover commands unanswered; viewer has no selection model (`coverage-surfaces-2026-11-28.md`).
- IO codec re-read skipped without `SEMIO_CURATION_IO_OUT`.
- Mounted persistent state/quota unverified; two-user Hub journey outstanding.
