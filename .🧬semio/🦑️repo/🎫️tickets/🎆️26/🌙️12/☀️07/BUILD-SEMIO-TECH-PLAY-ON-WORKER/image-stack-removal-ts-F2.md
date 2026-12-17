# F2 sweep: caching, laws, cleanup, lanes

- `fixed.dmg` became `fixed.dir` in caching tests/fixtures (nx graph, budget parent, publication, observation, prepared-worker), workspace-cleanup protection, managed-storage-protection, adoption, cut child-environment; darwin/dir ternaries collapsed.
- hdiutil mock ports removed from parent/owner/publication tests; `mac*` protectedScopes fixture rows removed (dead mac branches remain in the parent test source builder).
- Laws: `image-lease-readers` deleted with its schema-index entry and the orphaned `laws/texts`; direct-tool-spawn and raw-process-spawn tests use `tectonic`; direct-tool-spawn ledger row dropped; backends law now asserts no module names hdiutil/diskutil.
- Lanes: Rust doc and Python oracle no longer reference the deleted growth schema (sizing cross-check dropped).
- unit-hashes measure and host are not image specific: kept.
- Left for F1: process-side hits (`📦️artifacts/💾️cache/🧪️tests`, `🧪️testing/🎛️execution`, ledger/doc `@see` links under process).
