# Mounted Download Ingress

## Native owner and wire, 2026-12-18

`MediaTransfers::mounted_download_step` owns read, acknowledgement, close, and cancellation under the exact claimed operation and generation. Its `OriginalDownloadCustody` validates both the original source binding and caller loan. `PluginApp::mounted_download_step` now delegates to that actual media owner; the default refuses. This delegation alone is not reachable from an authenticated child.

The coordinated wire is `mounted-download-control` with instance, activationGeneration, operationId, generation, offset, action, and length. The command-ingress `mountedDownloadAck` must echo all identity and action fields, plus chunk, acknowledged and sourceClosed. The Store derives activationGeneration from the verified child/effect owner. The guest must compare the exact live NativeCloseKey before entering the same actor Source; pending work must retain the event, and returned bytes must preserve their funded ownership. The WIT event/result, projections, control driver and tests are not yet wired. No native build ran.

## Native control implementation, 2026-12-18

The schema, kernel Event and command-ingress receipt, WIT host/guest conversions, retained event serialization and actor dispatch now carry the coordinated mounted-download control. The driver validates canonical bounded u64 decimal fields and action/length, refuses a foreign live activation or closing instance, enters the live instance command Source, and invokes the real `MediaTransfers::mounted_download_step`. It retains a pending event until a page, acknowledgement or source close is produced. The result echoes the original identity and range; page bytes are the custody owner’s paid page copy. Receipt offset allocation is separately reserved. The renderer’s bounded queue recognizes the same control and accounts its retained strings.

Stock jco generated the actor types for this schema. Nine shared parser cases passed independent Ajv validation and exact u64 bounds; the corresponding Rust event-lift fixture is authored but unrun. `rustup run stable rustfmt` could not run because the installed stable toolchain has no manifest. No native compile or real component/host checkout was run, so type correctness, exact source compatibility, retained accounting, foreign activation refusal and read/ack/close/cancel behavior remain unverified. Keep browser activation gated until a matched native/component pair and source-bound end-to-end test pass.
