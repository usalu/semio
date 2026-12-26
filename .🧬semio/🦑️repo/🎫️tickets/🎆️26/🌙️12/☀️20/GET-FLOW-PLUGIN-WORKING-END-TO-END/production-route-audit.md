# Static route audit

The static route shim in `site/routes.js` is the persistence boundary for the published browser-only Flow site. Its bootstrap stage accepts arbitrary bytes and never checks their aggregate against the reserved digest, while the development owner in `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/📇️bootstrap-folder-mirror/🟦️.ts` decodes the archive and verifies the aggregate before staging. Publishing malformed or mismatched bytes can make the persisted document unreadable. Test malformed framing and aggregate mismatch, followed by a valid stage and publish.

The static blob route accepts any nonempty hash and stores bytes under it without checking the digest. The owner `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🟦️.ts` validates BLAKE3. Test that mismatched content is refused and cannot poison a subsequent valid write and read.

The IndexedDB transaction helper ignores rejection of its asynchronous body and does not reject its get promise on request error. Exercise read errors and body exceptions to verify fetch returns an error promptly and transactions abort.

A successor reserve intentionally replaces the previous owner epoch; the development owner explicitly documents and implements that contract.

These are source-inspection findings; no browser test was run.
