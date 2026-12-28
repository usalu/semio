# 🗄️ Two browser stores: ours and g1-m20's

Read-only, 24 Dec 2026. Theirs: published by g1-m20 at 11:01, not in this tree (sync is off). Ours: in this tree only, **never published**, so no peer knows it. Sources read; nothing run.

## Answer

**Keep our stored format for the release. Take their seam later.** Their idea (the browser answers the store worker's *folder* requests, so the peers' catalogue works on a static site unchanged, `/@browser/os`) is the better seam for the common feature, better than the provider port I proposed. Their storage underneath is weaker than ours. Both hold the same document bytes (the folder archive), so the two can be joined: their folder seam over our database.

## Side by side

| | ours | theirs (`📁️folder/🌐️browser`, `🗃️browser-documents`) |
|---|---|---|
| database | `semio-local-documents`, format 1 | `semio-browser-documents`, version 1 |
| stores / keys | meta, heads, checkpoints[id, revision], events, catalogue, thumbnails, references | heads[key], archives[key], events[auto]; key = `path\ndocumentId` |
| per save | new checkpoint with sha256, head moved, last 3 kept | the one archive overwritten |
| crash | one strict transaction; a damaged checkpoint falls back to the previous one | one strict transaction; no checksum, no earlier state |
| newer version | refused in words, untouched | refused (409), untouched |
| two tabs | Web Locks, database claim and expected revision (safe without locks); explicit take-over | Web Locks only; the next tab takes over by itself; **without Web Locks every tab writes, last one wins** |
| size, quota | 256 MB per document, "storage full" | no limit of its own, "storage full" + backup |
| delete | restorable until purged | final, after a confirm |
| list, rename, copy | events + projection; duplicate; thumbnails | heads; rename and remove as events; no duplicate, no thumbnails |
| export | `.semio-document` with its images; opens again | backup = document archive (whether images are inside: not checked) |
| keep-storage request | storage manager handed to the image store, which asks `persist()` (not checked for drawings without images) | not asked |
| built for | every change kept as events (the project's rule) | fewer moving parts (about 580 lines) |

**Collisions on one origin: none.** Different database, channel and lock names. Shared: the image blob database, with different holder names (`browser:<id>`, `browser-document:<key>`), so neither releases the other's images.

## Cost

- **Release with theirs today:** not advisable. It is not in this tree; its shell wiring depends on g1-m15 and g1-m20 work that just overwrote each other; our start view, thumbnails, take-over and image file are not wired to it; the rehearsed journeys run against ours.
- **Stay readable without a migration script:** release ours and freeze, as the common feature's browser format: database name, format 1, the seven stores and record shapes, holder `browser:<id>`, key `semio-local-documents:last`, the `.semio-document` container. The common feature then reads this database as it is; `{id, name, schema, changedAt, deleted}` maps directly to the catalogue entry. Their `BrowserDocumentRecordsV1` port (head, archive, commit, remove, append, events) can be written over our store; history, checksum and restore stay below it.
- **What would force a migration:** publishing their database as a released format beside ours, or letting both run.

## Watch out at the next receive

Their line is **on by default** wherever no hub is configured and `VITE_S_DATA_DIR` is undefined. With our `VITE_S_BROWSER_STORE=1` the same drawing would then be saved twice and listed twice. Before the first build after sync: one of them off (setting `S_DATA_DIR` empty, as `🧑‍💻dev/🏗️builder/🌐️vite` defines it, turns theirs off; not tried).

## Their static-site pages (`🧑‍💻dev/🌐️site/📄️pages`)

A start page (also `404.html`) and one entry page per editor for a **multi-editor playground** build. No address or product is named in them, and nothing published calls them except their tests. No overlap with `draw.semio-tech.com` as a single-editor site; nothing to switch to before the release. Worth taking over afterwards:

- `browserSupportV1` / `showUnsupportedBrowserV1` (`🗜️packed/🪟️notice`, g1-m20): says in words that a browser cannot run the editor, or cannot keep documents. Our release scripts showed no such check (built pages not inspected).
- the no-JavaScript and "first visit downloads about N MB" texts, and the language preselect.
- `packStaticSite` + packed loader (g1-m16): splits files a static host rejects; only needed if a release file exceeds the host's limit.
