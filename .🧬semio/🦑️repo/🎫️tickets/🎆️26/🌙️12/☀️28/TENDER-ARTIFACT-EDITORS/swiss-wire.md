# Swiss CRBX preservation control

Chromium exercised the production Tender worker's `export`, `import`, and `preserve` messages using both Semio companion forms. Python independently repriced the same position in both packages, converting the wire member to UTF-8 with a BOM and LF records. It added a deflated binary annex with ZIP extra fields, a binary comment, permissions, and a fixed timestamp. The sidecar package also used a binary archive comment.

The target belonged to an interleaved chapter and had native metadata that differed from its E1S projection. Chromium recovered the native identifiers, item order, project fields, and externally entered quantity and bidder price. A preserve with no edits returned the foreign bytes exactly. A second preserve changed the project title, position title, position unit, and description from two lines to three. Chromium reopened both edited packages with the expected tender and no import warnings.

Python `zipfile` checked both outputs independently for CRCs, companion JSON and archive structure. Python `Decimal` confirmed that the bidder's `A` status, quantity `4.125` and unit price `28.50` survived unchanged. The control compared unrelated IfA18 records exactly, including all G6 amount records, and checked the trailer count and mirrored project title. The deflated annex retained its local ZIP record, content, and metadata.

Native Rust reopened both Chromium editions with the expected tender and returned each archive byte for byte on a preserve with no edits. Chromium reopened the native Rust descriptive revision with the expected tender, original custom position identity and unit price `32.75`. A preserve with no edits also returned those native bytes exactly.

Run the four commands from the workspace. The scripts use `sia-reimport.json`, `sia-preservation.json` and the existing neutral SIA tender fixture. Generated CRBX files go under `🗑️generated/swiss-wire` at the ticket root.

```sh
ticket='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/TENDER-ARTIFACT-EDITORS'
repo tools exec node -- "$ticket/verify-swiss-worker.mjs" fixture
repo tools exec python3 -- "$ticket/verify-swiss-wire.py" fixture
repo tools exec node -- "$ticket/verify-swiss-worker.mjs" verify
repo tools exec python3 -- "$ticket/verify-swiss-wire.py" verify
```

Run the optional native import control with `repo tools exec node -- "$ticket/verify-swiss-worker.mjs" native` after generating `🗑️generated/swiss-native/descriptive-revision.crbx` using the native SIA test.
