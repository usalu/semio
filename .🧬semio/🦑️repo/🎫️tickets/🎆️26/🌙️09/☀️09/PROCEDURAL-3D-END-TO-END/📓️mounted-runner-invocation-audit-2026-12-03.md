# Mounted Runner Invocation Audit

The watcher gaps described below were addressed after this audit. Use the current [React transfer invocation](📓️canonical-react-transfer-acceptance-2026-12-03.md) and [WGPU identity invocation](📓️wgpu-mounted-identity-2026-12-03.md). Mounted execution remains pending.

This audit is read-only except for this report. Historical pinned diagnostics do not establish current acceptance. Wait for all 13 components to publish and separately complete current WGPU Wasm compilation before running these checks. Confirm the whole closure has current source witnesses and that no requester override shadows the published package.

## React

Use the canonical generation3d React prototype playground with an explicitly chosen agent owner and capture its complete fresh serve log under the ticket generated directory. Before starting it, record a fresh Unix epoch millisecond lower bound. Set the same `SEMIO_PROBE_RUN_ID` (unique safe identifier), `SEMIO_PROBE_OWNER`, absolute `SEMIO_PROBE_SERVE_LOG`, `SEMIO_PROBE_SERVE_AFTER`, and `SEMIO_PROBE_SOURCE_CUT` (`live` or the exact lowercase source digest) for both watchers. Set `SEMIO_PROBE_DEADLINE` in seconds if needed. Run from the workspace root:

```sh
repo tools exec --light bun -- "$T/🔍️canonical-react-watch.ts"
repo tools exec --light bun -- "$T/🔍️canonical-react-journey-watch.ts"
```

The first watcher binds the serve process identity, lease, log, private activation and receipt and runs example, bidirectional hover, selection and orbit. The second requires the same fresh, successful first marker and hover evidence, verifies the entire activated component closure against current source witnesses and delivered bytes, and runs `🐍️journey-probe.mjs` for authored examples and roles. It rechecks the lease afterwards.

The second watcher does **not** run the distinct export/import/reload row. Run `react-journey-probe.mjs` separately using the exact leased origin with `/?plugin=generation3d`, a unique output label, `SEMIO_PROBE_ONLY=9`, and sufficient `SEMIO_PROBE_MAX_MS`; ensure no diagnostic controls, module substitutions or historical core hash pins are inherited. Check the `9-export-import-reload` result and page errors, and revalidate the same lease and receipt before and after the separate run. This row exercises downloaded data, imported mesh and bounds, and reload persistence. The runner itself does not bind that independent row to a lease; that binding remains a manual gate.

## WGPU

Start the canonical root playground using `repo ./📜️script.ts dev playground generation3d wgpu prototype`, with a fresh log, after current artifact publication. The old ticket WGPU shell script documents an obsolete direct server and must not be used as evidence of canonical activation. With a fresh safe `SEMIO_PROBE_RUN_ID` and appropriate `SEMIO_PROBE_DEADLINE`, run:

```sh
repo tools exec --light bun -- "$T/🔍️canonical-wgpu-watch.ts"
```

The WGPU watcher waits for HTML specifically at `http://127.0.0.1:6118/?plugin=generation3d`, runs `wgpu-component-wire-proof.mjs --activated=wgpu` against that origin, then runs the full WGPU journey with `SEMIO_PROBE_ONLY` cleared and a 300-second boot budget. It verifies source witnesses for the whole activated closure, descriptor and install receipts and served component bytes. Its journey checks actual hover pixels, geometry, interactions and full role/example rows.

The watcher has no lease/process identity check and accepts any listener serving HTML at 6118 before its wire proof. Independently bind that port to the freshly launched canonical server and ensure it remains the same process through the run. Its component wire proof does not verify the WGPU renderer Wasm or establish renderer source freshness. Capture the exact post-start compiler observation before the compiler lane is retired:

```sh
repo tools exec --light bun -- "$T/wgpu-provenance-capture.ts" <direct-lane> <start-epoch-ms> "$PWD/.cache/b/p/m/renderer/513017abe154c7333be5/prototype/wasm" <exact-owner-source-path> <unique-label>
```

This selects one matching compiler observation and checks hashes and publication roster; its own result explicitly says `sourceFreshness: not-established`. Independently verify the renderer source witness and the served Wasm against the selected current output. Stable markers, the current JavaScript bundle, and old pinned observations cannot substitute for these checks.

## Input mismatch and acceptance gaps

The React watcher requires owner, log, epoch and cut inputs even though older documents mention a fixed 6018 port. Use the lease-derived origin; do not assume 6018. Conversely WGPU watcher hardcodes 6118. Plain WGPU playground does not accept the React-only source-cut argument. Do not feed stale port 6119 into the canonical watcher. Both successful watcher exits alone omit the separately run React document round trip and independent WGPU listener and renderer provenance checks. Neither the audit nor synthetic tests are mounted acceptance.
