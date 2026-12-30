# Swiss bid exchange across implementations

The browser builds invitations and offers from the shared single-rate and mixed-rate bid fixtures. The E1S and CRBX invitations use 8.1% VAT and the offers use 7.7%. The native sample invitations use 7.7% because their source bill already uses that rate. The mixed-rate files retain the 0%, 2.6%, and 8.1% allocations. The single-rate result is CHF −11.51 gross. The mixed-rate result is CHF 43.40 gross.

The TypeScript checks passed for browser E1S, 01S, CRBX, mixed-rate sets, and a separate reply archive containing original CRBX and E1S files. They used each original invitation and rejected an unpriced invitation used as an offer, a truncated offer, and a separate archive with a missing VAT rate. For E1S, CRBX, and mixed-rate sets, the browser codec also applied native offers against both native and browser invitations and browser offers against native invitations. The resulting Tender documents and amounts matched the fixtures exactly.

Python 3.9.6 and the repo Python runtime independently read the fixed-width records and ZIP inventory, checked archive CRCs, quantities, explicit contractor price markers including zero prices, and VAT records. They calculated totals with Decimal by rounding each position before summing and rounding the tax once per rate. The mixed set manifest matched the expected document and rate filenames.

Offline Chrome on macOS at 390 × 844 opened the staged Pages files and exercised an imported invitation, bid ranking, original bid download and application in the German UI. The browser-generated separate reply archive and the native mixed-rate offer both showed CHF 43.40 gross with the expected three rates. Each original download matched the uploaded file and each resulting Tendering download matched the priced bill field for field. These tests cover the fixture formats and browser integration. They do not exercise graphical file dialogs in the installed desktop application.

## Reproduce

Run these commands from the workspace root. Set the Hub test output directory before running the native Swiss transfer test so it writes six files to the ticket scratch directory.

~~~
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/TENDER-ARTIFACT-EDITORS"
export T
repo tools exec --light node -- "$T/verify-swiss-cross.mjs" generate
repo tools exec --light uv -- run python3 "$T/verify-swiss-cross.py" swiss-browser
export TENDER_PROFILE_TEST_OUTPUT="$T/🗑️generated/edited"
mkdir -p "$TENDER_PROFILE_TEST_OUTPUT"
repo tools exec --light cargo -- test --locked --manifest-path "🌎️hub/Cargo.toml" \
  -p semio-hub-tender-component --lib swiss_review_and_atomic_application
repo tools exec --light node -- "$T/verify-swiss-cross.mjs" native
repo tools exec --light uv -- run python3 "$T/verify-swiss-cross.py" edited
export TMPDIR="$T/🗑️generated"
repo tools exec --light node -- "$T/verify-swiss-cross-offline.mjs" \
  "$PWD/../tender.semio-tech.com" swiss-browser
repo tools exec --light node -- "$T/verify-swiss-cross-offline.mjs" \
  "$PWD/../tender.semio-tech.com" edited
~~~
