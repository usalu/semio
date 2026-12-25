# Flow · semio

Visual programming with node graphs that runs entirely in the browser. There is no server: documents are kept in this browser's storage, and "Export Document" saves a copy as a file.

Visuelles Programmieren mit Knotengraphen, vollständig im Browser. Es gibt keinen Server: Dokumente liegen im Speicher dieses Browsers, „Dokument exportieren“ sichert eine Kopie als Datei.

## Deploy

1. Commit **every** file of this folder, including `.nojekyll` and `CNAME`, to the branch that GitHub Pages serves.
2. In the repository settings, under Pages, publish from that branch and its **root** folder, and enforce HTTPS.
3. The site must be served from the root path of its domain, {host}.

Do not edit the files by hand; make a new build instead. Program files above 20 MB are gzip-compressed and split into `semio-parts/`; `semio-routes.js` joins them in the browser.

## Browser requirements

Chrome or Edge 137, Firefox 153, Safari 27 or newer (WebAssembly JavaScript Promise Integration), `DecompressionStream`, website storage allowed, and a computer with several GB of free memory.

## Documents and limits

Documents live in the browser that made them. Clearing the site data deletes them, and private browsing modes may not keep them: export what you want to keep. No sharing or collaboration (that needs a hub).

Licences: `LICENSE.md` and `NOTICE.txt`.
