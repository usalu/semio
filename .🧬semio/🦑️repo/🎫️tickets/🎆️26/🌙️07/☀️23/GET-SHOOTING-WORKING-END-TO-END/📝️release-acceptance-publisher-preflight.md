# Release acceptance and Pages publication preflight

Read-only preflight, 2026-12-28. No browser, release, or Pages write was run. Repository inspection: `20261228T102430535Z-97205-j0v6v8`, `20261228T102440988Z-97528-xcoqwg`, `20261228T102451838Z-97901-n9e1ex`, `20261228T102504735Z-98419-ln1tfq`.

## Current inputs and limits

- Existing Pages checkout is `/Users/ueli/Documents/3d-to-2d.semio-tech.com`, an actual directory. Its root `.semio-site.json` and sibling `.publishing` journal were absent at this check. Do not infer current checkout cleanliness from this metadata observation; recheck all ownership and contents before use.
- The graph-owned local-site output `.cache/b/p/m/vite/release/e8b1ae1c0e614b28/out` was absent at this check. A successful current native route may issue a different managed output: obtain the exact path and verified receipt from the completing owner, not from this historical pathname. The fresh accepted package is not yet demonstrated.
- The current real Forest fixture is 86,112 bytes, SHA-256 `3e7a899f252df311a7f0423f86c1628500f1237f5b63c800564137abe29a9ea2`; Bridge is 367,772 bytes, SHA-256 `92f82534b483e6cbe45a6adfd2ea2c6f534f09d90e55f785101c0ee9f837dd26`. Both are regular non-symlink files at the paths built into `run-browser-acceptance.py`.
- Reviewed prior ownership receipt `🗑️generated/prior-pages-receipt.json` is present and still hashes to `7c2f388c0ad7fb2c964d04a986d4d4fcd66ee22eb51850fa9c2cfd4aa50ed7fd`. This alone does not establish that the current checkout still matches it. Prior 1,498-file validation and ownership limits are in [pages-ownership-review.md](pages-ownership-review.md).
- Existing historical receipt paths measure up to 248 UTF-16 units at the ticket candidate and 263 within its `new/`/`old/` sibling installation journal; the actual checkout journal was 189. These are historical roster measurements, not a proof for the new build. Before any staging, enumerate the actual candidate, final path, and both journal branch paths, including all removals, and require every absolute path at most 256 units. If ticket staging cannot meet this restriction, do not create it or silently substitute an unowned destination. The recorded raw-build precheck and short destination dry-run do not by themselves establish receipt-pinned promotion.

## Browser runs after a real accepted candidate exists

From workspace root set the following variables to the real, receipt-verified candidate. The runners start an ephemeral localhost server and all generated artifacts go under the ticket. They run actual browsers, so do not run them until the release owner schedules them.

```sh
T='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-SHOOTING-WORKING-END-TO-END'
SITE='<verified candidate directory>'
repo tools exec --light python -- "$T/run-browser-acceptance.py" "$SITE" --chrome '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'
repo tools exec --light python -- "$T/run-cross-browser.py" "$SITE" --case chromium --case webkit
repo tools exec --light python -- "$T/run-firefox-bidi.py" "$SITE"
repo tools exec --light python -- "$T/run-firefox-bidi-import.py" "$SITE"
```

The Chrome runner currently defaults to all ten cases: strict release, Forest, retry, model formats, geometry, Bridge archive/reopen, keyboard, mobile, multi-shot, and startup; it accepts repeated `--case` to isolate failures. It limits each case to 360 seconds. Chrome at the supplied path exists. The Bridge case is essential to prove the actual byte-file survives export and reopen; the old release did not pass that full assertion. Cross-browser checks desktop boot, decoded preview, SVG, real Forest picker, model label and changed preview/SVG; its Chromium uses `channel: chromium` and SwiftShader. It sets the existing managed Playwright browser path, where Chromium 1248, Firefox 1555 and WebKit 2370 are present. The full cross-browser runner can additionally request `--case firefox`, but the managed Firefox launch previously failed before page load. Installed stock Firefox is present; its separate BiDi smoke passed startup on the *old* Pages package, and its separate picker/import extension remains unproven on a fresh package. Neither Firefox smoke establishes archive portability or WebGPU.

WebKit's old-package Forest import twice failed to register the model although a separate detached picker/file-read probe read the exact bytes; the fresh artifact has not been tested and the cause remains unknown. Set `SEMIO_BROWSER_DIAGNOSTICS=1` for the cross-browser command to collect bounded file input and FileReader observations when diagnosing an actual failed fresh run. The old runs are not evidence of fresh-release behavior.

For an uninstalled raw Vite artifact only, use `--entry '<actual HTML relative to SITE>' --asset-fallback '<reviewed catalog asset root>'` on these runners. Fallback serves missing `/mesh/` and `/🖼️assets/` only, not scripts or components. Omit fallback for candidate and installed Pages acceptance. Test the final installed checkout again without fallback.

## Canonical staging and promotion after completion

The canonical owner is `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts`; it generates the declared bilingual site and has no Git operation. Use only a newly verified real managed build, a reviewed, empty and path-safe candidate, and the actual contribution. Commands below express the sequence, not a grant to mutate Pages; the release owner controls any actual promotion. Resolve the real absolute or workspace-relative values, and compute the candidate receipt SHA-256 from the actual receipt before inserting it.

```sh
T='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-SHOOTING-WORKING-END-TO-END'
P='🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts'
CONTRIBUTION='✏️s/🧑‍💻dev/🎭️variants/🎥️shooting/🧬️schema/🔣️.json'
BUILD='<verified current local-site output>'
CANDIDATE='<empty, reviewed, path-safe ticket candidate>'
PAGES='/Users/ueli/Documents/3d-to-2d.semio-tech.com'
CANDIDATE_SHA='<sha256 of CANDIDATE/.semio-site.json>'

repo tools exec --light bun -- "$P" publish --build "$BUILD" --contribution "$CONTRIBUTION" --variants shooting --destination "$CANDIDATE"
repo tools exec --light python -- "$T/pages-check.py" "$CANDIDATE"
# Run all applicable candidate browser checks above; independently review receipt, actual paths and current ownership.
repo tools exec --light bun -- "$P" promote --candidate "$CANDIDATE" --receipt-sha256 "$CANDIDATE_SHA" --destination "$PAGES" --dry-run > "$T/🗑️generated/pages-promotion-plan.log"
repo tools exec --light python -- "$T/pages_plan_check.py" "$PAGES" "$T/🗑️generated/prior-pages-receipt.json" 7c2f388c0ad7fb2c964d04a986d4d4fcd66ee22eb51850fa9c2cfd4aa50ed7fd "$T/🗑️generated/pages-promotion-plan.log" --candidate-receipt "$CANDIDATE/.semio-site.json"
# After complete review and exclusive ownership rechecks, the owner invokes the same promote without --dry-run.
repo tools exec --light python -- "$T/pages-check.py" "$PAGES" --receipt "$CANDIDATE/.semio-site.json"
```

The existing checkout lacks a publisher manifest. A reviewed prior receipt is evidence, not automatically installed authority; determine the canonical first-ownership step and revalidate the current paths, hashes, protected `.git`, `CNAME`, `README.md`, unmanaged files and absence of concurrent writers before any write. The publisher supports exact `--adopt path=sha256` for differing unmanaged collisions, but that is not equivalent to ownership and retirement of the complete reviewed old site. The plan checker will reject plans that do not cover the supplied prior managed roster. Recheck candidate receipt and live checkout immediately before any actual promotion. Path and receipt verification do not prove browser behavior.

The live canonical publisher checks the destination, both journal branch paths and its manifest at publication line 520 before the dry-run return at line 523 (20261228T103352706Z-20934-3ghyjr). A dry-run targeting the proposed ticket candidate will therefore verify the actual new packed roster without writing that candidate. An overflow can use the reviewed raw-browser and direct destination sequence, with the canonical destination dry-run still enforcing the path limit.
