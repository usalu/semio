# Captured backup explicit import

The original `fresh-reconstruction-8fee71-ack-1139` document step failed with Plugin Recovery after 142.688 s. Its original page console was empty; that alone does not establish a native stall or identify the failure. The captured file is 8,154,128 bytes, SHA-256 `2385f0cd2c61548262012fd8823ee26137164fd9af0fc9603a72af3ab5c13f9e`. Its independently identified SPR document is `01a2b74e-c8a7-7cb6-ac70-7c78828c7327`. The original report identifies core SHA-256 `d31ee5767553d4cd900ae257cf53bb448622d26b1c88b30a0d88e7cf834a5919`.

In the pinned renderer, `🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx` lines 160–224 select and bounded-read the file, decode its archive, create a fresh app instance, invoke `loadAppDocumentArchive`, and publish after loading. `🔌️PluginRuntime/🔗️channel-adapter/🟦️.ts:220` delegates to the instance AppChannel. The sealed 8fee reactor `🔌️plugin/⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/📦️document-archive-commands/🦀️.rs:16–27` handles `LoadDocumentArchive` and calls `begin_document_archive_load`. This explicit whole-archive command is distinct from the mounted folder paged ingress; neither its progress nor its fault is established by the other route.

`🧪️remodel-live-journey/📜️backup-replay.mjs` reuses the real journey's served-core fingerprint and fresh session. It verifies the archive hash and size before opening the menu and again before selection. It compares the complete Results text to the original reconstruction, first verifies the fresh page differs, watches refusals, retains `healthy()` checks and a 600-second verification horizon, and uses the original screenshot/report runner. It does not reconstruct the project.

The replay additionally records bounded one-second UI progress/notice and archive-transfer performance-measure samples, page CDP exceptions, browser worker target lifecycle, best-effort worker error/rejection console output, and existing optional runtime traces. These are host observations: they are not native CPU attribution or a direct operation status/terminal receipt. Worker listeners can attach only after Playwright exposes a worker, so early worker faults can be missed; target destruction is not itself evidence of a fault. An idle-looking progress sample likewise cannot prove lack of native progress. The separate paged mounted probe has already observed productive native work for this headless archive, which must not be conflated with this whole-command route.

Non-browser check passed using `repo tools exec --light bun -- <ticket>/🧪️remodel-live-journey/📜️backup-replay.mjs --check`. After the parent coordinates browser capacity and provides the original candidate's server URL and matching published modules directory, run:

```sh
SEMIO_LANGUAGE=en SEMIO_REMODEL_TRACE_RUNTIME=1 SEMIO_REMODEL_EXPECTED_CORE_SHA256=d31ee5767553d4cd900ae257cf53bb448622d26b1c88b30a0d88e7cf834a5919 PLAYWRIGHT_BROWSERS_PATH="$PWD/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright" repo tools exec --light bun -- <ticket>/🧪️remodel-live-journey/📜️backup-replay.mjs --url <candidate-url> --published <matching-modules-directory> --packed --out <ticket>/🗑️generated/captured-backup-replay
```

The core fingerprint is checked against the served packed resource and the supplied materialization before browser launch. No browser or native build was launched for this preparation.
