# Flight 89: the receipt carries `grantFormat`, the gate reads it (drafts, nothing applied)

Flight 88 (live): schema `release/🔣️.json` and verifier `✅️verification/🟨️.mjs` accept the OPTIONAL `grantFormat` (test `✅️verification/🧪️tests`), plus `hostGrantWriteFormatV1` / `grant_write_format` with vectors.

Flight 89, after every launcher accepts the field:
1. `python3 apply.py`: the release writer emits `grantFormat` from `Protocol.grantFormat` (+ its test `writer-test.ts`, red first on the missing export).
2. Verified read (installation module, option 2): `verifiedInstalledGrantFormatV1(options)` next to `verifiedInstalledNativeReleaseV1` in `✅️verification/🟨️.mjs`: `pair()` keeps the verified receipt's `grantFormat`, the export returns it for the active release or `undefined`. Test: a temp home with a constructed generation (pair record, release-source.json whose sha256 is the pair's `release`, binary).
3. The gate gets the read through the framework-neutral port it already receives (`HostCapacityPortsV1`): a new optional port `installedGrantFormat?: () => number | undefined`, the products-side caller (`repo` frontend wiring) supplies the installation module's function; the gate writes `hostGrantWriteFormatV1(protocol.grantFormat, {grantFormat: port()})`.
4. Flight 90: format-10 fold (`T/fold-format10/apply.py`, `T/mem-drafts/grant-priority-required/apply.py`) with `downgrade(row)` and its shared vectors.
