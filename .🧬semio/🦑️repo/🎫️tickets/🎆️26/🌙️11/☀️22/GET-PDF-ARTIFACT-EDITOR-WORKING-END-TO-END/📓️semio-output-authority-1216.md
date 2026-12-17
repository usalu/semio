# Semio output authority repair

The scheduler and remote cache already requested a task and output authority predicate that the local store did not export. The store now supplies that predicate and applies it to both ordinary and single-flight lookups. It validates task identity, declared exact or glob output custody, normalized relative paths, duplicate and nested file conflicts, and existing directory ancestors before accepting a cache entry. Remote unpack already applies the same predicate before writing blobs. Relative path boundary handling now permits legitimate names such as `..edition` while refusing parent traversal.

Local entry lookup also refuses non-regular, linked, oversized, malformed or replaced entry files and treats ordinary filesystem failures as cache misses while preserving cancellation. This closes the independently reproduced directory-entry failure in the existing physical lookup regression.

The path-boundary fixture and SQLite provide independent path and custody checks. Focused managed run `20261216T150855674Z-18121-dj7nhx` passed three tests and 51 assertions covering capture and restore, local and remote authority, a deterministic competing flight, symlink ancestors, and physical lookup. Before the repair, the existing path test failed on the missing export and the physical test failed on a directory entry.

Changed files: `🐙️semio/🗄️store/🟦️.ts` and `🐙️semio/🗄️store/🧪️tests/path-boundary.test.ts` under the repository build tools library. No service restart or heavy build was run.

A later live source change removed the store authority export and its lookup hooks while the scheduler continued to import and invoke them. The connected authority smoke failed during promotion. The store now again checks task identity, declared exact and glob outputs, path normalization, duplicate and nested file conflicts, and filesystem ancestors before restoring entries. Local and single-flight lookups apply the predicate, and physical lookup checks the file identity and preserves cancellation.

The broader regression also found that the action-receipt store method, schema definitions, public types and backend handling were missing while the neutral cache operation still declared the query. These were restored. The parser accepts attached option values beginning with a dash, validates the closed request schema, and clears an inherited action when aggregate status is requested. Managed run `20261216T203530264Z-31974-urguxl` passed five tests with 95 assertions, including independent SQLite and AJV oracles. The preceding broad run failed on the missing action receipt and argument handling before those corrections.

Files changed in this repair are the Semio store, schema, public types and backend, plus `🏗️build/⚙️operations/🟦️.ts`.
