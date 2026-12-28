# Vite static artifact generation module audit

The semio backend’s `siteSourceGrant` path imports `🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🎫️generation/🟦️.ts` for `isStaticArtifactProducerTaskV1`, then combines its predicate with `isSelectedStaticPrerequisiteV1` before delegating the static-task environment. The exact module and its containing generation directory were absent live during this check. The module was also absent from retained lanes repo-1 through repo-4. A narrow scan of the OS Dev subtree found no moved implementation of that export.

Authenticated fleet mesh reads were attempted for g1-m01, m02, m06, m16 and m18. They remained pending; individual m01, m02 and m16 requests did not answer within 12–15 seconds. A timeout is not evidence that a peer lacks the file. No exact bytes or authoritative move were established, so no production source was created or reconstructed. The other missing static-task import is assigned separately.
