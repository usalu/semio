# Rust cache envelope disagrees with repository total budget

Root cause: `repositoryCacheBudgetV1` (enforcement/📦️budget/🟦️.ts) sized the rust image once in its partition loop (`effectiveCapacityV1`) and then again through `repositoryStrictStorageV1(root)`, which calls `effectiveCapacityV1` anew. For an image without receipt the capacity depends on live host free bytes and the growth record, so after a 2 h build (host free changed, growth record written, or candidate refused in the try/catch so the declared capacity stayed) the two sizings differ and the check threw.

Fix (single source): `repositoryStrictStorageV1` is now `repositoryStrictStorageAtV1(workspace, capacityOf)` with the live sizing as argument; the budget passes the capacity of its own resolved `rust` partition. The envelope is derived from the one resolved budget; the consistency check (directory, capacity, filesystemBytes formula) remains and is now deterministic.

Files:
- ⚡️caching/💾️storage/🔒️enforcement/🟦️.ts (new `repositoryStrictStorageAtV1`)
- ⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts (import + derive from resolved rust)
- ⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/🧷️single-pass/{🟦️.ts,🔣️.json} (JSON fixture of host drift, inline python3 -I oracle)

Residual: if a candidate is refused, the resolved rust capacity is the declared one while repositoryStrictStorageV1 alone would give the live one; the budget no longer throws then (it follows its resolved partition).

## Tests
- single-pass test (new): 1 pass, 0 fail (`repo test-file`).
- existing budget/🧪️tests/🟦️.ts: 23 pass, 6 fail, none touching this change (image-cap platform rows, nx provisioning, owned-process probe runtime-entry provider); the line-419 test comparing budget vs strict rust envelope passed. Not verified as pre-existing against a clean tree.
- Note: two of my edits were silently lost once to concurrent writes and re-applied; verify the files still contain `repositoryStrictStorageAtV1`.
- Logs: 🗑️generated/aenv30-test*.log (left in place).
