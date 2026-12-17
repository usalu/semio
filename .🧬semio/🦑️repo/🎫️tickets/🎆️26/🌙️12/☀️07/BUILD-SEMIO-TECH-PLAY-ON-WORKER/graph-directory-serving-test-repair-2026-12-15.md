# Graph Directory Serving Test Repair

Installer run `20261216T033620753Z-1728-3o5sbz` exposed a stale `GraphStoreBackend::Mounted` production reference in `public_catalogue.rs`, owned separately. A framework-wide Rust scan also found two references in `📥️opening/🏪️store/🔒️custody/serving.rs`. Both tests now pass `GraphStoreBackend::Directory`. The active serving-copy test returns from the proven-copy route before backend access and retains its no-store-hold assertion; the ignored live-store diagnostic now selects the supported backend.

The diagnostic's discovery path `.cache/b/g/image.json` is still valid: the directory backend schema explicitly declares `receipt: image.json`, `anchor: fixed.dir` and `root: m`. No marker change is needed. A post-edit framework Rust scan found no same-line `GraphStoreBackend`/`Mounted` reference; the production owner changed its reader concurrently. Other `mounted-image` literals found in Rust are a comment or generic timing test labels, not graph backend selections.

No test or compile was started while the coordinator ran installation. The existing active test and the ignored live diagnostic remain to be verified by the normal Rust test route.
