# Draw can retry a stalled release update check

After a verified digest mismatch or missing release file, the active worker tells its tabs and asks the browser to check for an update. A browser update check whose promise never settled kept this single-flight guard alive. All later stale assets joined the stalled check and could not ask the browser again. The same wait was present in the offline refill path.

The worker still broadcasts stale before asking the browser. It now releases its check after 15 seconds and can ask again on a later confirmed release change. Asset requests still reject mismatched bytes. This bounds the worker's own wait. The browser may continue the original update operation.

- The deterministic worker asset fixture returned an error for changed bytes and reproduced the missing deadline. Run `20261230T042516277Z-72300-fgl0wv`.
- After simulated expiry the first fetch event finishes, the deadline is cleared, and a second verified mismatch starts a new update check while the first browser promise is still held. Independent Node passed `20261230T042531802Z-80729-4wdf4c`.
- The full Bun startup and worker suites passed 169 tests. The synthetic Vite-built package passed staging, digest-pinned promotion, installed-byte verification and connected packaged boot/worker recovery. Runs `20261230T042531834Z-80730-yli4n7` and `20261230T042531813Z-80728-6vizi7`.
- The actual native Draw and Chromium runs remain queued. This fixture uses a controlled browser update port.
