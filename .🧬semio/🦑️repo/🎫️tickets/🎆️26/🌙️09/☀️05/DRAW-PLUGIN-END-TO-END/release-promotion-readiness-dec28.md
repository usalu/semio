# Draw release promotion audit, December 28

Read-only source and local evidence review; no pack, build, browser or Pages modification.

The managed pack entry is `repo ./📜️script.ts dev browser-pack draw <distribution> <candidate>`; it requires the receipted canonical release Vite artifact and admitted Cargo registry. The packed candidate then enters the contribution publisher, whose CLI declares `publish --build <folder> --contribution <file> --variants <a,b,…> --destination <folder> [--dry-run] [--deployed-release <id>]`. Promote the resulting site candidate with `repo 🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts promote --candidate <folder> --receipt-sha256 <sha256> --destination /Users/ueli/Documents/draw.semio-tech.com [--dry-run] [--deployed-release <id>] [--adopt <path>=<sha256>]...`. Pin the actual new receipt and current destination digests; the earlier p2 digest and dry-run cannot authorize a different candidate.

Publisher generates empty `.nojekyll` and replaces that path with generated output. Promotion validates receipt hash and candidate files, uses digest-pinned adoption for unmanaged conflicts, rejects unused adoptions and protected paths, and reports written, removed and unchanged paths. The old export lacked digests; the earlier p2 dry run used explicit current-byte adoptions and projected 177 files, 100 written, none removed. Recompute for the actual candidate and live checkout.

Draw contribution specifies a bilingual single editor, browser-local storage and no initial example; the packed release must retain the bilingual preview disclosure. Existing checkout has CNAME and .nojekyll. Local files alone do not establish remote Pages branch, build settings, DNS or published state.

After promotion, compare each receipt-listed file to its candidate digest and enumerate destination extras separately; verify .nojekyll, CNAME, entry and component receipt. This proves local bytes and owned file set only, not remote deployment or runtime behavior. Previous synthetic publisher fixture already performed candidate-to-destination file comparison, but cannot certify the fresh candidate.

Sources: browser-pack-vite-custody.md, static-pages-delivery-dec28.md, p2-promotion-dec28.md, promotion-inventory-dec28.md, and site publication source.

The second independent promotion auditor recomputes adoption hashes only for paths in the current export and checks the destination for protected file overlap. Against preview 3 it found 177 owned files, 89 additions, 77 matching existing files and 11 digest-pinned adoptions. CNAME, README and the old export inventory all have separate saved hashes. The tool also has a post-install mode which verifies every managed byte and enumerates retained old paths. It has not been run against a production installation.

## Trace cursor callsite audit

Read-only source inspection: the shared trace module currently exports an unscoped global window-ID map and `useToolRunTraceCursorEcho(windowId)`. Board2dHost's board-context-menu-and-drop line 211 and World3dHost's fit-and-presence/attractions line 49 both invoke that one-argument hook. Its cleanup deletes by window ID, so a second root sharing an ID can overwrite or delete another root's cursor. A two-argument view-state reader alone does not provide scoped publication and safe retirement.

The World3dHost trace component test imports `claimTraceCursor`, absent from the shared module, and lines 224–237 use root-scoped claims, publish, and release. This is a separate exported API drift that prevents this test from loading. Restore the complete scoped claim/ownership contract and wire both hosts to the same root as contributions refresh, then test overlapping claims and cleanup ordering. No browser, test or compile was run in this audit.
