# ♻️ Files Overwritten on 27 December 2026, 02:17

The replica wrote older content over this Mac's unpublished third pass: all eight house documents, their 40 style renditions, the author scripts, and the staffage framework parts they need (schema, contracts, catalog and house validator, evaluation, representation, depiction, volumes, polygon, tests, fixtures, `r3-*` tools). Same fault as blocker g1-m17-310.

- Last good versions: `.cache/f/lost/<id>/`, each with `.lost.json` naming path and hash. For all 16 house documents (ticket and catalog) the lost version equals the release of 25 December in `~/Documents/staffage.semio-tech.com` (commit b24be387).
- Until these framework files are restored, the live validator does not know `layout`, `materials[].colour` and `opacity`, and the houses of the fourth pass cannot be published.
- Three files were edited after the overwriting and need a merge, not a copy: `🔨️modules/🗂️catalog/🟦️.ts`, `🔨️modules/🎨️depiction/🟦️.ts`, `🔨️modules/📤️export/🗿️model/🟦️.ts` (also `📦️packages/🟦️typescript/🟦️.ts` and `README.md`).
- Other staffage assets (animals, appliances, objects) and the React client have lost versions too; not judged here.
