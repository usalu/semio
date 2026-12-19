# 🏁️ Final Status — Architecture Course Redeploy Readiness (2026-12-19)

## Release

- Built with `site-direct.ts build release` and staged with `site-stage.ts`: "no problems for https://semio.iek.uni-hannover.de", 143 files.
- Synced into `/Users/ueli/Documents/architektur-und-technologie.de`: 44 git entries; `CNAME` was kept.
- The bundle speaks wire version 11 (fingerprint `33b1c3e94d4cdd65`). **Deploy the site and the matching proctor image together**: an older proctor (wire 10) refuses this client, and the new proctor refuses older clients.
- Smoke test of the staged site on 6062, mobile 375 and desktop with `?show=everything`:
  - It renders.
  - The only errors are the expected CORS ones from localhost.
  - When the proctor is unreachable, the client backs off to about one `/instance` request per 10 s.

## Verification

| Area | Result |
|---|---|
| Course React suite, run in 10 chunks (`probe/react-chunks.sh`) | 1258/1258 |
| tsc on the course React package | 0 errors |
| Idiom browser run (see `📐️design-spec.md`) | 239/243 in the full run; the 4 failing tests, at viewport 430, fixed and 81/81 green when rerun. Not re-run at the other viewports after the audit change. |
| Pet-walk e2e (`pets` project, `--workers 1`) | 23/23 |
| Chaos, 100 learners (`🌪️chaos-report.md`) | d1, d2 and d3 pass; d5 on a proctor without the ordering rule fails, as intended |
| Rust answer path, presence and fleet suites | pass, see `🧪️gate-report.md` and `🌪️chaos-report.md` |

## Last fix

- **Pets and the away lane.** Cursors now cross devices, so a peer whose anchor is not on this screen is shown as a name in the away lane (`data-edge="away"`) instead of being hidden. `peerGlances` now skips the away lane, so pets glance only at cursors that point somewhere on this screen.
  - Test: `🧪️tests/🐾️pet-companions/🟠️layer`.
  - The `placePeers` docstring is updated.

## Open (owner)

- Push the Pages repo and deploy the proctor image at the same time.
- Production values: the imprint and privacy URLs, the ACME email, a public GHCR image, the archivist commit and the workflow run.
- g1-m05 (Windows worker): copy the missing `🛠️preparation/🟦️.ts` into `C:\semio`, or adopt a complete snapshot. See `🪟️windows-worker-g1-m05.md`.
- Pre-existing fleet failure: the compaction test "committed topology switches automatic on" fails because `staleHours` is 168 in code but 12 in the topology. The native `repo fleet status` binary also needs a rebuild.
- Not covered by the idiom states: the identity dialog and the introduction steps.
- The 2 h chaos mode was not run.
