# Lowpoly release continuation on 2026-12-27T14:21:18.044Z

The managed release, native preview tests and Rust setup are still queued. The catalogue stage has top priority. Its earlier preflight and generated stage completed, and the genuine Surface browser artifact still has its receipt. No new Lowpoly release receipt or Vite output exists. The Pages checkout is clean.

| Stage | Required MB | Deficit MB | Queue reason |
| --- | ---: | ---: | --- |
| stage:catalog | 1792 | 2350 | memory |
| Native preview Cargo | 3207 | 3765 | queue-order |
| setup | 1024 | 1582 | queue-order |

The native test now needs 3,207 MB in the live ledger. The 2,112 MB shown in earlier observations is its floor. Disk space remains above the managed hard floor. No safe cleanup candidate was established.

The [source closure audit](live-source-closure-current.md) found the scoped relative imports, native module mounts and literal embedded resources present. The live catalogue still withholds Lowpoly for a stale channel, and the checked-in descriptor has no examples. The [bounded build audit](catalog-bounded-path-followup.md) traced public component readmission and descriptor ownership. It found no supported route that could run before or replace the queued catalogue stage. Packaged browser journeys, complete native tests, and promotion to Pages still depend on current build output.
