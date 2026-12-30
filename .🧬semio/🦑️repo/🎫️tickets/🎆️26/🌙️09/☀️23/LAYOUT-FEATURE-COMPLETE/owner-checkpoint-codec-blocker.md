# Owner checkpoint codec blocker

Repo bootstrap run 20261226T155716020Z-20006-4ij35d could not import `./🗜️codec/🟦️.ts` from the graph owner-checkpoint loader. The loader directory contains no codec; a search of the live framework found the two imported codec symbols only in that loader and its call sites. It is not a wrong path to another existing implementation.

The loader and its v2 gzip schema were modified together at 15:56:41 UTC and the tests at 15:56:04 UTC on 2026-12-26, indicating an active extraction. The schema describes compressed and plain lengths and SHA-256 digests, but the missing implementation and independent codec fixture were not found in the graph tree. The concurrent work was left unchanged.
