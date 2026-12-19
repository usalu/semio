# 🚀️ Backend Readiness — 2026-12-18, 14:15 release

The proctor (Rust, SQLite) behind Caddy, as `🎓️teaching/🏛️architecture/📚️course/🚀️deploy` defines it.

## Verified on this checkout (macOS arm64)

| Check | Result |
|---|---|
| Deploy drift (`deploymentDrift`: Dockerfile, compose, Caddyfile, workflow, READMEs, bundle against `🚀️deploy/🔣️.json`) | no drift |
| Deploy contract tests (`🧪️tests/🧪️deploy`: schema via ajv, compose/workflow via `yaml`, Caddyfile, bundle `.env` and steps) | 48 / 48 |
| Course valid in the Rust core (`proctor check 🔣️.json`) | 10 quizzes, 13 badges, fingerprint `42cdc2f5…` |
| `teaching-proctor` Rust tests | 66 / 66 |
| `semio-framework-course-presence` (incl. the excel/grasshopper pattern fix) | 13 / 13 |
| `semio-framework-course-tests` | 118 / 118 |
| `semio-framework-server-tests` | 123 / 123 |
| Course React typecheck (14:05, after both agents froze) | 0 errors |
| Course React suite | 1229 / 1229 (show-mode agent, 14:04); `deputy-and-contract` 29/29 in 4 of 5 runs here: one test fails at random under machine load (a different one each time) |
| Site unit suite, folder by folder (14:30, after the clips test was updated to the five Stud.IP links) | 993 / 994; the one failure is `🧱️local-stack` › "runs the same installed Vite CLI under each declared runtime", which also failed before today because this Mac's `repo tools exec bun` is broken |
| 100-learner chaos run against the debug proctor (see `🌪️chaos-report.md`) | passed, 0 presence refusals, exact totals |
| Review proctor restarted on the new binary and course | serves, catch-up 551/551 events |

## What this machine cannot do

- **Image build** (`docker-image-build`) runs only on a native Linux x64 host. There is no Docker on this Mac. The fleet's only Linux x64 machine (g1-m04) refuses work because its disk is full (1.9 GiB free; one action needs 3.5 GiB).
- **A native macOS release build** was stopped twice by the machine's memory guard (exit 143), not by a compile error. It is not the deploy artifact.

## Known risk

`deputy-and-contract` has a load-dependent flake (1 of 29 tests in about 1 of 5 runs on this loaded Mac). If the workflow's check job fails on it, rerun the job. My full-suite runs on this Mac were terminated from outside (SIGTERM) after about 30 s, so the full count comes from the agent's run.

## Release path

1. The archivist machine commits the replica to `main` (`commit` skill). The last commit was at 07:06, so the chaos and presence fixes are not in `main` yet.
2. GitHub → Actions → "architecture course" → Run workflow on the default branch, with `proctor` checked; `site` stays off until the imprint and privacy URLs exist. Repository variable `ARCHITECTURE_COURSE_RUNNER` must name the Debian 12 x64 runner. The check job gates on unit tests, the course typecheck and the release rehearsal. Then the image is built, checked (`docker-image-check`, `docker-stack-check`) and pushed to `ghcr.io/usalu/architecture-course-proctor` as `sha-<commit>-<image id>`.
3. On `semio.iek.uni-hannover.de`, copy `compose.yaml` and `Caddyfile` out of the image (or use the `docker-stack-bundle` bundle). Write `.env` with `PROCTOR_TAG=<printed tag>`, then run `docker compose up --detach --wait`. DNS A/AAAA records and ports 80/443 (tcp+udp) must be open. Caddy obtains the certificate itself.

## Open owner items

- `site.legal.imprint` and `site.legal.privacy` in `🚀️deploy/🔣️.json`: these block the site publish, not the backend.
- The ACME contact email for Caddy, if one is wanted.
- After the first push, make the GHCR package public so the host pulls without a login.
