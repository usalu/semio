# Owner Observation Fixture Invalidation

The two command-closure invalidation failures were caused by the manual `SEMIO_TEST_ARTIFACT_DIR` override. It placed the synthetic source workspace below the ticket's generated directory. The observation policy deliberately treats paths below the `.🧬semio/🦑️repo/🎫️tickets` sequence as machine-local. Source paths in that fixture therefore did not contribute physical witness rows. The Repo-owned Bun test preload already provides automatically cleaned scratch suitable for source observation. The verified command leaves the artifact override unset.

| Source and fixture placement | Result | Repo run |
| --- | --- | --- |
| Frozen `bdd9b31b53ac`, ticket-generated fixture directory | Both invalidation cases reproduced | `20261216T105018781Z-93567-zm3n20` |
| Same frozen source, standard scratch | 2 passed, 34 assertions | `20261216T105405479Z-98953-7ksvrj` |
| Live source, standard scratch | 2 passed, 34 assertions | `20261216T105405485Z-98952-7qj0od` |
| Both complete live owner split suites, standard scratch | 9 passed, 129 assertions | `20261216T105507348Z-719-w5hw30` |

The ticket probe in `20261216T105353174Z-98649-bt1adl` confirmed that the fixture source path is machine-local. A fresh discovery found `library/x.ts` after the import edit, while the ticket-scoped closure witness kept the old digest even across an event-loop turn. This isolates the difference to fixture-placement policy. A Darwin inode alias did not satisfy the source owner's physical ancestor checks and was abandoned. No product files or graph filtering rules were changed. Authored diagnostics remain in the ticket and the isolated scratch was removed.
