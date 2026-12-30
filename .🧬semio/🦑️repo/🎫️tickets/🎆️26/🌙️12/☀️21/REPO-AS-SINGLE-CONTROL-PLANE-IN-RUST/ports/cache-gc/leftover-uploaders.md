# Leftover uploaders (applied 22 Dec; the lifetime constant lives in `📤️uploader/🏁️end/🧬️schema` because the fleet schema is embedded by Rust)

Two faults behind the 36 orphaned `--semio-unit-cache fleet-upload` processes.

1. **The uploader had no end of its own.** It exits after 15 idle minutes, but a job that waits (store unreachable) keeps it alive for up to 24 h, and nothing looks at whether its root still exists.
   Repair (`📤️uploader/🟦️.ts`, policy): it ends when the root is gone, never creates a removed root again, and ends after `uploader.lifetimeMilliseconds` (30 min). Waiting jobs stay in the spool; the next build or the sidecar starts a new worker.
2. **Tests reached the real store.** Test processes inherited `SEMIO_REMOTE_CACHE_ENDPOINT` and `…_TOKEN`, so any build in a test queued and uploaded for real.
   Repair (test preload `🟨️bun/🧹️scratch/📜️script.ts`): both are removed from every test process; a test that needs a store passes its own fake. At the end of the run, processes that still name the run's scratch directory are ended and the run fails.

Cases: `📤️uploader/🧪️tests/📌️ends` (root removed, lifetime), `🧹️scratch/🧪️tests` (leftover detection with a Python oracle, no live store).

Proof runs:
1. A throwing `afterAll` in a preload fails `bun test`: yes (exit 1, 1 fail). With the real preload, a test that leaves a detached process fails the run and the process is ended.
2. Existing tests that need the real store: none found. All TypeScript tests below `remote-cache` and `unit-cache/🛰️fleet` were run with the store variables unset; the failing files were run again with a dummy store: same failures (one load-dependent signature hammer case differed). Not run: the three fleet files that compile with cargo (`🧪️tests/🟦️.ts`, `🌳️rooted`, `🧷️session`), and tests elsewhere (static search: none reads the variables from `process.env`).

The end-of-run kill matches only command lines that name this run's own scratch folder. Windows has no leftover check yet (no `ps`).
