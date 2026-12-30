# CAD Pages Current Promotion Audit

## Current destination (2026-12-28)

The earlier rc5 baseline instructions in `cad-pages-final-install-checklist.md` describe the legacy checkout before it had a native receipt. They are superseded for the current Pages checkout. The destination now owns `.static-site.json`; do not pass the old baseline receipt to the native publisher when replacing this deployment.

The current candidate is `/Users/ueli/.sbc/rc13-qual`, release `9069a1f237f0`, with 1,522 qualified stage files. Its `index.html` is 14,596 bytes with SHA-256 `c5737aec342f1a1949dce6f8a2f3c9ea9ddbf37129a5dba288a2e4bacc4d14bb`, exactly matching the installed checkout index. The installed `/Users/ueli/Documents/cad.semio-tech.com/.static-site.json` records release `9069a1f237f0`, `deployedRelease` `3c5f0a81d422`, and 3,031 receipt-owned files; its SHA-256 is `973d1baccdc5f3cb0d47891f292cd3832c4544333d85e9c09d8ab2894416a6b2`. A read-only independent pass hashed every listed destination file: 0 missing and 0 changed. The `semio-site.json` SHA-256 is `5e9778fdef5948e5fd2ef7cbf6aca36c1d3dcf2292eaadfa1bf0ce6b7bbd72e2`.

A separate byte comparison of the qualified stage against the destination found 1,522 identical files. The only other two paths are expected installer metadata differences: stage `CNAME` ends with a newline while destination `CNAME` does not (both name `cad.semio-tech.com`), and the destination receipt also carries retained old-release paths. The current stage is therefore the source already installed, not an unpromoted candidate.

The public `https://cad.semio-tech.com/` returned HTTP 200 and its index referenced release `9069a1f237f0`. Read-only `git ls-remote origin HEAD` reported `9e0b334c431fc1605f721b07a0c28ca1c8865ed3`, matching the clean checkout `⛳wip` reference. This independently confirms the public entry and local source lineage; the installed receipt remains the byte-level destination authority.

## Fail-closed promotion recipe

For the next candidate, use the official command from the repo router with the **unpacked raw distribution** as source and the actual Pages checkout as target. First run dry-run with the currently public release explicitly pinned:

```sh
repo /Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📜️script.ts static-site cad <unpacked-raw-distribution> /Users/ueli/Documents/cad.semio-tech.com --verified-preview "$qualified/.static-site.json" --deployed-release 9069a1f237f0 --dry-run
```

The official CLI verifies required inputs, packs into a disposable temporary directory, validates the installed receipt and every previously owned destination byte, then prints write/replace/remove/unchanged paths. Reject the preview if it removes any `r/9069a1f237f0/` path, changes stable `cad-assets` bytes, or reports an unexplained removal. Dry-run deletes only its temporary pack and does not create or alter target files. Once reviewed, run the exact same command without `--dry-run`; it uses the existing destination receipt, so no baseline argument is appropriate.

The `--verified-preview` option pins every file in the exact browser-qualified candidate during both calls. The actual CLI rejected differing built bytes and a malformed receipt before making either install. It accepted the original build and generated a byte-identical receipt in the matching case. [Exact CLI witness](/Users/ueli/Documents/semio/.cache/f/runs/20261228T043939830Z-54772-g4za8l/output.log) · [Static-site suite](/Users/ueli/Documents/semio/.cache/f/runs/20261228T043947567Z-55016-3pbrzw/output.log)

The real promotion path is serialized by an exclusive `<checkout>.publishing.lock`; it writes a fsynced pending journal, renames it to `.publishing/journal.json`, moves replacements/removals to a rollback area, installs new files by rename, and installs `index.html` last. On failure it calls recovery; a later non-dry run also recovers an interrupted transaction first. After local placement, rerun the receipt-byte check. The public index follows the checkout owner's commit, push and Pages deployment. The native implementation and CLI are in `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🟦️.ts`, `📤️installation/🟦️.ts`, and `🏃️execution/🟦️.ts`.

Save an exact pre-install copy of the destination receipt as the independent verifier's baseline. Use the same explicit deployed release as the promotion command:

```sh
repo tools exec --light python -- -I "$ticket/production/verify-cad-native-site.py" "$qualified" --require-extensions --installed /Users/ueli/Documents/cad.semio-tech.com --baseline "$baseline_receipt" --deployed-release 9069a1f237f0
```

The verifier checks the qualified release, retained previous and explicitly deployed closures, stable assets and every installed byte as one set. A three-release disposable publication accepted the fresh deployed pin and rejected the obsolete one. The installed real checkout and the shallow private staging root have enough path headroom. The full ticket path would extend an existing renderer publication path to 303 UTF-16 units, beyond the publisher's 256-unit limit. Keep native materialization custody and receipts in the ticket and use the short private publication root for the transaction. [Retention witness](/Users/ueli/Documents/semio/.cache/f/runs/20261228T043600578Z-44214-k1dztl/output.log) · [Path measurement](/Users/ueli/Documents/semio/.cache/f/runs/20261228T043534967Z-42878-jc57p5/output.log)
