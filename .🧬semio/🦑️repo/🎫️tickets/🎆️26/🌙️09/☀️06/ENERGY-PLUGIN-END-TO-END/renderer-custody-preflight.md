# Renderer archive custody preflight

Read-only observation before the other owner's batch: `browser-store/🔒️custody/🟦️.ts`, `🔒️custody/🧱️active/🟦️.ts`, and `🔒️custody/🧹️recovery/🟦️.ts` are absent. `repo claim who` reported custody root and `🛤️archive-lane/🟦️.ts` held by `checks_publication`, and recovery held by `root`; the active leaf and store root were unclaimed at observation. Do not treat an unclaimed missing file as an invitation to duplicate the batch.

The current archive lane imports `withBrowserCustodyV1`, `browserCustodyHolderV1`, and `withActiveBrowserCustodyV1`; its Store type requires `BrowserCustodyAuthorityV1`, `authorizeWriterCustody(id, epoch, permit)`, and `write(..., {epoch, custody, ...})`. Its guarded callback depends on the returned generation and exact document identity. Current store root exports none of those custody types or methods. The scenario and focused tests additionally require `reserveCustody`, `readCustody`, `createReserved`, `purgeReserved`, and recovery; existing library tests also name reservation and archived-create methods missing from this live root. The first two archive-lane tests still expect an epoch-only PUT to succeed, while the two newer cases require custody; the owner must reconcile those assertions with the intended final authority rather than merely satisfy the imports. The five formerly absent library fixture files are now present.

After the owner declares a coherent batch, run this bounded non-browser preflight from the checkout (do not run against the partial cut):

```sh
SEMIO_LANGUAGE=en SEMIO_REPO_SEAL=sealed SEMIO_REPO_SELF_REINSTALL=off repo tools exec --light bun -- test \
  '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧪️tests/🛤️archive-lane.test.ts' \
  '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧪️tests/delete-lock.test.ts' \
  '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧪️tests/writer-presence.test.ts' \
  '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧪️tests/📚️library.test.ts'
SEMIO_LANGUAGE=en SEMIO_REPO_SEAL=sealed SEMIO_REPO_SELF_REINSTALL=off repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/recovery-worker-oracle.ts'
SEMIO_LANGUAGE=en SEMIO_REPO_SEAL=sealed SEMIO_REPO_SELF_REINSTALL=off repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/release-imports.ts'
```

The archive-lane tests cover forwarding a guarded write and refusing a stale epoch before the callback. Delete-lock covers same-document lock exclusion and no takeover during an active guarded operation; library tests cover purge fencing, identity reservations and retained blobs. These use an in-memory store or mocked locks: they do not prove actual browser IndexedDB/Web Locks interleavings. A later real two-tab browser custody check remains necessary. The import scan separately reports the deliberately generated Flow binding until built.

Pages recovery reads catalogue, head and the exact checkpoint through the scoped `indexed-db/📥️records` read-only primitive, with type-only imports from the writer root and no custody request. The earlier runtime dependency on the writer root was fixed by the owner after this audit; the real bundle dependency witness and fake IndexedDB exact-byte and separate-namespace tests passed in run 20261230T021454914Z-74809-1cp0j2. Re-run the oracle after the custody batch to guard that separation. No custody product file was changed, and no test or browser was launched during this audit.
