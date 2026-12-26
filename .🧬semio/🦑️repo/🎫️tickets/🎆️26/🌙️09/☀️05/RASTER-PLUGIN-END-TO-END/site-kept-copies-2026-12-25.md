# Kept copies of a document and the other publish items (site layer), 2026-12-25

## Kept copies (`site/routes.js`)
Per document: the newest save, the one before, the last that opened, and every copy that failed to open. Bytes are stored once per content (`documents[<uri>\n<documentId>\n<sha256>]`), the record in `meta` names them; record and bytes change in one transaction. With a full store the one before is given up, never the one that opened; if the new copy still does not fit, the save answers 507 and everything stays.

| request | meaning |
| --- | --- |
| `GET /semio-backbone?uri&documentId&attempt=1` | the copy to open; marks it as attempted; headers `x-semio-copy`, `x-semio-set-aside` |
| `GET …` without `attempt=1` | plain read, no mark |
| `POST /semio-backbone/opened?…` | it opened (must be sent, else the next start sets it aside) |
| `POST /semio-backbone/failed?…` | it did not open: set aside |
| `POST /semio-backbone/start` | once per page start (`boot.js`): whatever is still marked is set aside |
| `GET /semio-backbone/aside?…`, `…/aside/<sha256>?…` | list and download the set-aside copies |

Limit: closing the tab during a long load also sets that copy aside (kept, downloadable). The page side (choosing the next copy, notice) is geometry's and is **not there yet**: until the page sends `attempt=1`, nothing is marked and behaviour is as before.

Laws: `site/routes-cases.json` (11 cases), run by `site/routes.test.ts` against an in-memory stand-in with a quota; `site/routes-cases.js` can also run them against a browser's IndexedDB (not done yet).

## Loader and packer
- `limits.html` (EN and DE) and a source link on the loading screen; numbers read from the sources by `site/limits.ts` (from l2n: 128 MiB per document, 48 MiB of pictures, 4.2 megapixels). The README uses the same lines.
- Parse-checked only; not packed, not seen in a page.

## Notices (`notices-stay-on-l2n.patch`)
Warnings and errors stay until closed, information goes after 12 s and does not replace an open warning; program notices (including "scaled down") are warnings and stay. Web and native with the shared timing fixture; dry run clean, **not typechecked or compiled**, laws not run.

## Empty start
The page already opens no example on a static site (`bootsExampleV1` with `VITE_SEMIO_STATIC_SITE=1`); it depends on the build setting `SEMIO_STATIC_SITE=1`.
