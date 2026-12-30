# 🚦 Release gate corrections, 29 December 2026

- `site/gate-1228.sh` retains all 12 scenario invocations and logs, accumulates nonzero statuses and exits nonzero if any fails. Bun is selected by `repo tools exec bun` instead of a macOS cache path.
- `site/upgrade.mjs` captures IndexedDB documents before and after the wall edit. A retained download must match the complete bytes of a document changed by that edit; an equal-sized different file fails. This is not a browser run.
- Cross-platform limitation: the existing gate remains a POSIX shell and Perl orchestration, and the browser scripts still choose Chrome/Metal. The repo-owned Bun lookup removes the fixed platform path but does not establish native Windows or Linux browser support.

## Verification

`SEMIO_LANGUAGE=en repo tools exec --light node -- <ticket>/site/gate-test.mjs` exited 0 and printed exactly:

`PASS: byte vectors and gate success/failure; all 12 scenarios run`

The mock gate test checks both an all-success run and a typed-entry exit 17, verifies the latter yields gate exit 1, and verifies all 12 logs are written in both runs. The byte vectors compare the implementation against Node Buffer equality and exercise a same-length mismatch. `SEMIO_LANGUAGE=en repo tools exec --light bun -- --version` exited 0 and printed `1.4.2`. No browser or Pages operation was run.
