# WFC 5b13 variant evidence checklist

Expected cut: `5b131f38a02bf2a5ce6c8b6bedf5095024954dc5655d380643447879a22ee14f`. The alternate products root is `/Volumes/SemioWFC-State/b/p/m`; the authored component path is `<products>/c/<cut>/browser/prototype/modules/🀄️wfc`. At this audit the partition existed but the cut root, module, singleton completion, font and Bitmap activation did not; no smoke was launched.

For **each** of Bitmap, Grid2D, WFC2D, Grid3D and WFC3D:

1. Wait until the exact-cut launch has published the WFC singleton browser module, its sibling `.r/🀄️wfc/receipt.json` and `.c/🀄️wfc/completion.json`, the completion-selected immutable model, font and support assets, and that variant's `runtime/react/<variant>/activation/🔣️receipt.json` and session. A published Surface or other renderer alone is not WFC readiness.
2. Record the actual launch origin, variant, process/instance identity and source cut. Use the stock owned activation helper and the ticket's `wfc-5b13-verifier-input.ts` plus `verify-wfc-activation.py` as described in `wfc-5b13-receipt-input.md`. Supply a separately established complete support roster. The helper chooses model paths from the completion; the Python verifier by itself accepts caller-supplied evidence paths, so arbitrary model or transpile paths do not prove that association. The verifier is read-only and does not issue custody.
3. Independently observe the browser's actual network responses for the WFC bridge, every requested core and supporting assets at the real origin. Hash their response bytes and match them to the published browser/support evidence before and after the probe; record missing, failed, transformed or changed responses rather than assuming a filesystem receipt proves serving. The instance may have its own module root, so prove the bytes served by that origin, not merely a shared cut directory.
4. Run the existing `wfc-bitmap-smoke.ts` scenario with the actual variant and origin, using distinct ticket-generated outputs and the English and German locales. Record example initialization, solve completion and its variant-specific changed canvas or solved world projection, any errors and the output paths. The scenario dispatches by variant despite its filename. Do not equate its preview digest, activation digest, browser receipt hash and raw component Wasm hash.
5. Recheck the same activation identity and served hashes after the probe. Store separate variant evidence and report any failure or timeout without treating another variant's success as its own.

Each variant has a separate session, activation and listener. They may share the same WFC module bytes but activation hashes can differ with supporting bundles. Start the remaining launches only after their owner coordinates capacity and the initial publication; source-cut demand can re-enter native component scheduling, so parallel fanout must not assume it is compilation-free. The readiness and commands in `wfc-5b13-receipt-input.md` supersede the older 6ae1 cut references in the earlier smoke plan. No browser, build or server was started in this audit.

## Browser driver and serve preflight

Read-only inventory found the repo Playwright package and playwright-core installed. Its browser registry requires Chromium and Chromium headless shell revision 1248; the repo-owned Playwright cache contains both matching revision directories, installation-complete markers, and executable macOS arm64 files. This is installation presence, not a browser launch or a successful preparation proof.

The official time-travel CLI prepares the browser and calls ensureDevServe. Its --serve origin is not a source-cut capability: the helper reuses an answering listener without independently checking its variant or cut, and if no server answers it spawns an ordinary server without forwarding a held cut. No hard no-spawn CLI option was found; --activated affects only the spawned request. Verify the actual held listener and served receipt/bytes before and after the probe and require the reuse outcome. The separately prepared direct runProbe fallback can avoid replacement only if it never invokes ensureDevServe and runs the same scenario and driver. No browser, server or compiler was started by this inspection.

## Served WFC bytes

After the repository's held receipt and variant activation are established, run before the browser probe from the workspace (substitute the actual literal-loopback origin and variant; output filenames must be unused):

`SEMIO_MACHINE_STATE_DIRECTORY=/Volumes/SemioWFC-State repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️19/DEV-WFC-WORKING-FOR-ALL-ARTIFACT-EDITORS/wfc-served-bytes.ts' bitmap 'http://127.0.0.1:PORT' './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️19/DEV-WFC-WORKING-FOR-ALL-ARTIFACT-EDITORS/🗑️generated/bitmap-served-before.json'`

Run the same after the probe with output `bitmap-served-after.json` and the before file as the fourth argument; the script refuses any difference in cut, variant, origin, receipt or file roster/hash. Repeat with unique filenames for grid2d, wfc2d, grid3d and wfc3d. It enforces literal loopback, no redirects, exact byte hashes and stable disk and receipt files; it streams each core and bridge from the declared static module route. It does not prove listener process identity, activation digest or receipt authenticity by itself; use the independent held verifier and listener identity checks as well.

Repo light fixture run 20261217T001856929Z-54343-ozi6qf passed 9 checks including rejected redirects, remote origins, changed bytes and changed disk. Wrong-state launch failed closed before any network request in session 69532. No listener or browser was started.
