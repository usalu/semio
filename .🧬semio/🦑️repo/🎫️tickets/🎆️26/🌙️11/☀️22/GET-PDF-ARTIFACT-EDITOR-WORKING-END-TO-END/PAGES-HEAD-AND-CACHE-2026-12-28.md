# Pages head, browser notice and deployment cache (2026-12-28)

## Findings, verified against the installed site

1. Head: confirmed. No `lang`, no `theme-color`, two description metas, no canonical, `og:url`, `og:image` or Twitter card.
2. Browser notice: confirmed. It named Chrome and Edge only; the JSPI fault text and the shard worker message pointed Firefox users at a flag.
3. Installer: confirmed. Obsolete hashed bundles were removed in the same publication.

## Cache decision: retain one generation

The installer keeps the previous release's hashed files under `🧶️bundles/` and records them in `.semio-pdf-pages.json` as `retained:<sha256>`.

A reload-on-failed-import was rejected: a failed entry script never reaches application code, workers, styles, fonts and wasm fail outside the import hook, a reload can return the same cached entry page, and it discards in-memory edits.

- Republishing the same release keeps the retained set; the next release drops it.
- A locally edited retained file refuses the installation; a deleted one is dropped from the record.
- Retained bytes count against the 1 GiB limit. Rollback is unchanged.
- The flat manifest of the live checkout reads as "everything released".
- Verifiers accept retained entries only for hashed bundle names with matching digests. They cannot prove from the current seal that the set is exactly the previous release's.

Limits: `🔌️plugin-modules/`, `renderer-modules/` and `🖼️assets/` have stable names and are overwritten, so an old shell may load new content there. Two publications within the 10 minute cache window strand the first entry page.

## Head and notice (staged, not applied)

`STAGE-PAGES/apply.py live` applies them. Run it only after `🗑️generated/rel48-run.log` contains `ended with exit code`, then assemble again.

- One description joining en and de, `theme-color` for light and dark, a head script that sets `lang` from the stored `setLocale` choice, else the browser languages, else nothing.
- Canonical, `og:url`, `og:image` (1200x630 crop of a real product screenshot from `live-user-test`), Twitter card.
- Notice and fault texts name Chrome 137, Edge 137, Firefox 153, Safari 27. Sources: [MDN Firefox 153](https://developer.mozilla.org/en-US/docs/Mozilla/Firefox/Releases/153), [Safari 27 JSPI](https://github.com/mdn/browser-compat-data/pull/30552). Chrome and Edge 137 from the search summary.

Already live but unused by the assembly until applied: `📘️stdio-pdf/🏗️builder/📰️page/🔣️.json`, `🖼️assets/🖼️social-preview.png`, `🧪️tests/📰️head/`. The head test fails against the live generator until `apply.py live` has run.

## Tests

Passed: `pages-handoff-test.py` (new retention cases, SQLite oracle), `pages-handoff-oracle.mjs`, `pages-publish-guard-test.py` (9), `pages-publish-rollback-test.py` (9), `verify-installed-pages.test.mjs` (Node and Python verifiers, new retention cases), `verify-pages-interrupted.py` (it was out of date with the installer's signature and is fixed), the static server surface script, the variant route test, and against staged copies the head test (parse5, vm) and the browser support tests (4).

Run `pages-*.py` with `repo tools exec --light python3 --`; the system `python3` lacks `hashlib.file_digest`.

Not run: a browser build with the staged generator, the styling suite (its `semioHostHtmlString` expectations are updated by `apply.py`), `verify-pages-http.mjs`, `verify-deployed-pdf-edge.mjs`, `verify-pages-current-domain.mjs` (manifest reading updated only).
