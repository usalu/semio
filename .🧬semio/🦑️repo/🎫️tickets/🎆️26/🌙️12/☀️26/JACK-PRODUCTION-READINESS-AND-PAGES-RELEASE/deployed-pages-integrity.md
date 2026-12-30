# Deployed Jack Pages integrity

On 2026-12-29 UTC, the Pages output checkout at `/Users/ueli/Documents/jack.semio-tech.com` verified as build `605681ad7aeaa06e`. Repo verified the complete local payload of 191 files and 72,879,666 bytes. The local checkout was clean at commit `17fa9eeaff62da6b212978171813a1d08c10ef16`, with default branch `⛳wip`, `.nojekyll`, and `CNAME` set to `jack.semio-tech.com`.

Public HTTPS returned a manifest byte-identical to the local `semio-site.json` in Repo run `20261229T144735592Z-25687-9542xq`. All seven browser entry files were independently fetched with HTTP 200 and matched the local SHA-256 values in `20261229T144811670Z-31757-epizl3`. The requests covered the home page, 404 fallback, both service worker files, and the playground HTML, app module, and worker module.

All four public Wasm modules returned HTTP 200 and `application/wasm`. Their response bytes matched the local files in run `20261229T145118857Z-62177-okbh6y`.

| Module | Bytes | SHA-256 |
| --- | ---: | --- |
| Playground language server | 2,139,071 | `c1e772dbd6d0297ecef693506e2e0574c6d13b7b2ce02ef01396f375803355f4` |
| Surface worker | 1,372,545 | `a857ee67469f043c26faa1856c6ec423dc8cb280feb40264bcb71734d8c8169e` |
| Graph worker | 2,022,643 | `4e13ef84e8ea252bd02385d45198852987886525355deb6c4c8c4dee317dfe92` |
| Editor worker | 1,098,470 | `c0b815aab55be19cfc4aa9d05d881ef5d0d02252ee9a80cb7a72881de60ed916` |

The GitHub repository connector confirmed `usalu/jack.semio-tech.com` is public and its default branch was `⛳wip`. The unauthenticated Pages settings endpoint returned HTTP 404. Hosting configuration and the full public asset inventory were outside this verification. This verifies the deployed prior build. A fresh source build still needs release acceptance.

[Deployed Jack](https://jack.semio-tech.com/)

A clean Chromium context connected to the public playground in Repo run `20261229T145335983Z-84000-m6b8s5`. It ran a query, cancelled a larger synthetic local query using the keyboard, retained the editor selection and focus, and ran another query. The same browser context then went offline, reloaded the page through the installed service worker, and completed another query without a page error. The verification script is [deployed-playground-smoke.ts](deployed-playground-smoke.ts).

The full editor at the public root also booted and offered the real completion for `MATCH (a:Pi`. One keyboard Undo restored the typed prefix and one Redo restored `MATCH (a:Piece`, with focus retained and no page errors, in run `20261229T150244255Z-68757-dpy60u`. The first probe read the value immediately after sending Undo and failed before the asynchronous editor update. The corrected [browser regression](editor-assist-history.ts) waits for the committed input state.

The public graph preview passed keyboard navigation in `20261229T150522793Z-89365-18vey7`. Enter on a node change and Space on an edge change both moved focus to the selected item and set its accessible current state. The browser used a clean context and synthetic local queries.
