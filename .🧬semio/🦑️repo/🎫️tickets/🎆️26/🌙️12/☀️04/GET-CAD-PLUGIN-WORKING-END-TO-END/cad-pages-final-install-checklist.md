# CAD Pages final native install checklist

This replaces the older custom-publisher steps below. The final candidate route is the OS dev script `static-site cad`; `production/publish-site.ts native-baseline` is used only once to convert the currently installed legacy checkout into a validated baseline receipt.

## Current Pages and baseline evidence

Read-only checkout state: `/Users/ueli/Documents/cad.semio-tech.com` is clean on `⛳wip`, `origin/HEAD` is commit `1bf9d6098d73f70ffa652de5f9053140bffe1572`, and `CNAME` is `cad.semio-tech.com`. Its `index.html` selects active release `3c5f0a81d422` (SHA-256 `d75f136c416f73bcd22b7272dbf242c07b6f709d13401c551f1770ae7be68228`). Current `r/3c5f0a81d422/🧾️packed.json` is 1,232 bytes, schema `semio.web.packed-files/v1`, SHA-256 `bbc8da33ca0697a6f0cb010bdde2d3377f9f28ca3a7eea82711ff3f12bc8fe97`; it binds the 338,981,155-byte CAD core hash `eaa067e4bc69ead9acb13ec05660f875af5cd4598973805f324c8e4bc1f2cc02` to 51,660,311 gzip bytes.

The current Pages root has no `.static-site.json` and no `semio-site.json`, so the first `static-site cad` promotion needs an explicit baseline receipt. The exact legacy stage `/Users/ueli/.sbc/site-v192r` is separate from the Pages checkout and has the same current entry release; do not use the new private raw/candidate stage for baseline generation.

Root already generated `🗑️generated/cad-pages-rc5-baseline.json` with `SITE_STAGE=/Users/ueli/.sbc/site-v192r` and `SITE_TARGET=/Users/ueli/Documents/cad.semio-tech.com`. Run `20261226T204435862Z-99164-pshhrl` passed all 1,521 stage files. The receipt is 306,573 bytes, SHA-256 `c254b19f00f52cda27972613768bcc59029a1679ff8c9be8b39c597a75ed5f64`, `release=3c5f0a81d422`, `deployedRelease=3c5f0a81d422`; it covers 1,120 files under `r/3c5f0a81d422/` and 393 `cad-assets/` files. The native baseline source checks all stage paths against the distinct checkout and verifies `origin/HEAD` Git blob IDs for its active release and `cad-assets`.

`release` in a receipt is the entry selected by that receipt’s stage; `deployedRelease` is the release currently selected by the pushed `origin/HEAD` entry. Both are currently `3c5f0a81d422`. The older `b62e9e71c9b6` closure is absent from the baseline receipt. Treat it as unowned and unverified by this baseline; it is not the deployed release ID. The static-site installer only removes receipt-owned paths, so the baseline dry-run will not remove it, but will not attest it either.

## Exact preview command

The OS dev router registers `static-site` through `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📜️script.ts`. After the final unpacked raw CAD distribution exists, preview it against the real checkout with the baseline and the currently deployed release ID:

`repo /Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📜️script.ts static-site cad <unpacked-raw-distribution> /Users/ueli/Documents/cad.semio-tech.com --baseline /Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/🗑️generated/cad-pages-rc5-baseline.json --deployed-release 3c5f0a81d422 --dry-run`

The CLI packs into a disposable temp directory during dry-run; it does not install to Pages. Review every listed change: no `remove` path may start with `r/3c5f0a81d422/`; all 1,120 baseline paths there should be `unchanged`. `cad-assets/` paths are stable URLs and must remain unchanged or be refused if a same-name byte differs. No removal or ownership claim should be made for `r/b62e9e71c9b6/` from this receipt.

## Publish and verify

After the candidate is accepted and the dry-run plan is reviewed, run the same command with `--dry-run` removed. The CLI creates the new `semio-site.json` release, installs its versioned `r/<new-id>/` payload and writes `.static-site.json` containing `release=<new-id>` plus `deployedRelease=3c5f0a81d422`. The retained `r/3c5f0a81d422/` bytes remain in that receipt for the still-pushed Pages entry.

Record the resulting `.static-site.json` SHA-256 and the new `index.html` release ID, verify the old deployed release files still exist and match the baseline hashes, then record `repo tools exec git -- -C /Users/ueli/Documents/cad.semio-tech.com status --short --branch` and the complete diff before commit/push. The baseline is one-use: after this promotion, `.static-site.json` is the previous receipt, so later runs omit `--baseline` and pass the newly deployed release ID after the candidate is pushed.

Run the independent post-install check with `repo tools exec --light python -- -I "$ticket/production/verify-cad-native-site.py" "$private_packed_stage" --installed /Users/ueli/Documents/cad.semio-tech.com --baseline "$ticket/🗑️generated/cad-pages-rc5-baseline.json"`. It checks the complete qualified candidate and verifies the live receipt and file bytes against the exact union of candidate, retained release, and retained stable assets. The fixture in `20261226T213810788Z-26555-81m7qx` accepted that union and rejected modified retained bytes. The separately kept `b62e9e71c9b6` closure is outside the receipt and should also have no Git changes.

Existing unit source confirms retention semantics: `static-site/🟦️.ts` retains paths under `previous.release`, explicit `deployedRelease`, and the site’s stable roots; it validates every baseline file before promotion. Its dry-run change callback lists `write`, `replace`, `remove`, and `unchanged`. The old `production/publish-site.sh all` custom publisher is not the final rc5 install route.

## Exact candidate preview comparison

Before applying the final preview, compare every write, replace and remove path and the total size to the union of the browser-qualified private receipt with the retained deployed release and stable CAD assets. Run `20261227T075102394Z-19810-kahf56` exercised this comparison against the archived RC9 preview. It matched all 3,030 paths and 221,681,970 bytes. The final candidate also adds root `semio-update-worker.js`. An independent post-install check repeats the receipt and file-byte comparison against the actual checkout.
