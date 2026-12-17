# Directory Shared Read Gap

Both the public `📁️directory/🤲️shared-read/🟦️.ts` facade and its canonical process implementation are absent in the live tree and in the examined retained cuts c12174b71443, ddb5623e9f50 and b03377150cd5. Invocation admission, graph, cache collection and sidecar consumers require this contract. The surviving image reader is not established as an equivalent directory reader: it uses the `native-fixed-image:` resource and has a no-lease case when the lease directory is absent, under its image/mount assumptions. Aliasing it without proving the directory writer custody and lease lifecycle would weaken safety, so no facade was created.

A complete repair requires the authored directory lease resource and matching exclusive-writer authority, schema, implementation and existing concurrency fixtures; direct package re-export is appropriate only after that owner exists. No current process or cache was changed.


## Recheck 17 December

The optional graph adoption, invocation admission and cache collectors still name the missing owner and facade. The current directory fixed receiver does use `native-fixed-image:` for its writer custody, but the surviving image reader can issue a no-op lease when the lease directory is absent; the intended directory reader’s policy, authority and equivalence across all directory backends are not present. Existing graph tests only exercise a fake lease port, so they cannot prove the missing real writer exclusion. Live, c121, ddb and b2d were checked; no complete directory shared-reader source was found. No alias, invented lease resource, or remote sidecar bypass was added. A genuine repair requires the directory-owned schema and real reader/writer contention proof, including missing-lease-directory and shutdown cases.
