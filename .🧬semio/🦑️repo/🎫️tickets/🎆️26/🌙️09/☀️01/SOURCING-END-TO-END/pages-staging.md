# Sourcing GitHub Pages staging

Run the repository commands from the workspace root. Put the candidate and receipt under the ticket’s generated directory. The dedicated deployment checkout is `/Users/ueli/Documents/sourcing.semio-tech.com`.

```sh
ticket="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"
candidate="$ticket/🗑️generated/site-dec28"
receipt="$ticket/🗑️generated/pages-release-dec28-receipt.json"

SEMIO_OFFLOAD=never SEMIO_LANGUAGE=en repo dev browser-site sourcing "$candidate" --build
SEMIO_OFFLOAD=never SEMIO_LANGUAGE=en repo capacity run --memory=2048 -- repo tools exec node -- "$ticket/pages-smoke.mjs" "$candidate" --receipt "$receipt"
SEMIO_LANGUAGE=en repo tools exec --light node -- "$ticket/stage-pages.mjs" "$candidate" /Users/ueli/Documents/sourcing.semio-tech.com "$receipt"
```

The first command consumes a current release model and matching linked browser module for Sourcing and all twelve catalogue extensions. The governed component producer is tracked in [the release cut audit](PAGES-RELEASE-CUT-AUDIT.md). A retained prototype can be exercised separately with the catalogue-only mode. Staging requires the release receipt.

The second command verifies the pinned channel, all component and catalogue descriptors, semantic receipts and decoder assets, before exercising the exact candidate through Chromium. It checks catalogue contents, localized interaction, painted preview and offline reload in English and German on desktop, phone and tablet. Desktop also exercises keyboard preview, Details, stock CSV import and export, document library, history, portable archive, model placement and reference photos. A separate fresh-page desktop journey for each locale enters Viewer, invokes Copy with no selection, and requires both the empty-selection fault and Editor becoming active after its first click. Separate runs verify that curation works with WebGL unavailable. The receipt includes file fingerprints and the measured startup, preview, curation and reload times.

The last command checks the receipt against every managed file, verifies the checkout’s CNAME and current owned files, and installs the candidate through the journaled publication transaction. It rejects missing browser evidence, stale fingerprints, path conflicts, edited managed files and unowned collisions. The staging tests exercise recovery and preservation of checkout metadata in disposable directories. Staging prepares local files for the checkout owner to commit and push.

## Source drift during managed compilation

The working copy of the stock import cursor changed after capture `7b733c72a30b`. This is a transitive Sourcing curation dependency. The next candidate attempt can reuse the sealed source explicitly and then export the owned site product to the disposable ticket destination. The named source lane protects the component cut from ongoing work in the live checkout.

```sh
SEMIO_OFFLOAD=never SEMIO_LANGUAGE=en repo dev browser-site sourcing release --component-source=7b733c72a30be74fa59fcdd9bba4bb7f33f84b92c4ad6352fc9fc891bc8f887a
SEMIO_OFFLOAD=never SEMIO_LANGUAGE=en repo dev browser-site sourcing "$candidate"
```

Run the independent browser and staging commands only after the candidate product is available. The normalized replay and candidate publication remain pending while the original frozen build runs.
