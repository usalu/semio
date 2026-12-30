# 🧹️ 99 — the `readText` path is removed

**Apply after the first green check** of `apply-all.sh` + `14e-page-retries-and-tests.patch`: `patch -p1 -F0 -E -i 99-remove-readtext.patch` from the repo root. `-E` is needed, or the removed files stay behind empty. **Nothing was compiled or run**; edited Rust only parses.

## Removed
- Draw extension: `📡️text/` (capabilities `readText`, `readTextCancel`, resource owner). A small `DrawExtensionResources` keeps the drawing claims; `evaluate`, `evaluateCancel`, `readScene` remain.
- Framework drawing: `🔐️scene-read/📝️text/` with its schemas, store text pack, store `identity`/`epoch` (only text leases read them), JSON bridge functions, re-exports, two schema index rows.
- Preview: `received_text_layer`, `evaluated_drawing_layers_with_text`; both preview windows call `render`.
- generation2d: `🧵️preview-eval/📝️text/`, editor `📝️text-preview/`, commands `flowDrawTextResolve` and `flowDrawTextScan` (manifest, routes, law counts, fixtures, hub component descriptor).
- Procedural `🪟️preview-scope/` (its only user was the removed path).

## Moved onto `readScene`
- Draw guest law: authored Unicode text arrives in a `readScene` page (replaces the read and cancel laws).
- Scene pages: Unicode text split over several pages reassembles whole (replaces the chunk law).
- Preview laws and fixture: unicode, affine, fill, stroke of text now come from pages; the two "reply" rows became scene rows (TypeScript law updated).
- Mounted text law: waits for page reads; its input moved to `🔤️generation2d-mounted-text/🔣️.json`.
- Dropped with their subject: the reply-binding schema laws, the generate window's "asks only its handle" law, the decimal law.

## Follow-ups
- Refresh `Cargo.lock` (draw no longer needs `value-native-owned`, drawing no longer `value-source-hold`; `pack` is a dev dependency of draw).
- Repackage draw and generation2d; the hub descriptor was edited by hand.
- Run: draw, drawing, preview, generation2d editor/viewer/preview-eval tests, the mounted text law, `bun test` on the scene-layers law.

## Verification
Applies with `-F0 -E` to a copy of the tree after the whole patch list as of 2026-12-23 ~05:00 (118 patches, 14e included); no old name is left there (only unrelated TypeScript `readText` file readers). If a later patch touches the same files, this one must be regenerated.
