# Closure proof stamp mismatch (reference 44cdfe22)

## Symptom
`Original closure read child refused: Error: Closure proof authority descriptor stamp mismatch (ctimeNs)` failed whole `repo run` commands. A retry often passed.

## Where it is raised
- `closures/👷️closure-read-worker/🟨️.mjs`, `requireClosureReadDescriptorV1`. This is the child that opens each proof leaf and compares `fstat` with the stamp captured earlier (`dev:ino:mode:nlink:size:mtimeNs:ctimeNs`). The role `authority` is the receipt leaf.
- `closures/📡️session/🟦️.ts`, `runClosureReadCohortsV1`. It wraps any child `failure` frame as a plain `Error("Original closure read child refused: name: message")`.

## Root cause
1. The `immutable` descriptor class compared all seven stamp fields. A ctime-only move (macOS xattr, indexer or replica daemon touching metadata, identity, size and mtime unchanged) was refused as if the bytes had changed.
2. Even when the stamp really moved (a real concurrent edit), the child raised a plain `CLOSURE_DESCRIPTOR_STAMP` error, and the session wrapped it as a plain `Error`. No retry layer (`retryOnConcurrentEditV1` or converge) recognised it, so the command died after the 30–90 min graph read.
3. The siblings were inconsistent: `Closure proof descriptor changed/shortened` (child), and `recheck` in `closures/🟦️.ts` (`ancestor`, `directory`, `leaf` and `absence` changes) were all plain `Error`.

## Fix
- Descriptor protocol (`🔁️churn/🧷️descriptor/🟦️.ts` plus its schema text): new `descriptorDriftV1(expected, actual)` returning `same | touched | moved`. `touched` means only `ctimeNs` moved. `immutable` now accepts `touched` and still refuses any other field after the bounded re-observation. `descriptorRefusalV1` takes the layer (`from`).
- Worker: uses the tolerant verdict at open and after the read. `descriptor changed` and `descriptor shortened` now carry codes `CLOSURE_DESCRIPTOR_CHANGED` and `CLOSURE_DESCRIPTOR_SHORT`. The type, size-bound and stamp codes are unchanged, so integrity failures stay typed (`CLOSURE_DESCRIPTOR_TYPE`, `CLOSURE_DESCRIPTOR_SIZE`).
- Schema (`closures/🧬️schema/🔣️.json`): `Protocol.concurrentEditCodes` declares the three codes that mean "a captured file moved".
- Session: exported `closureReadFailureV1` turns those codes into `concurrentEditV1("descriptor", path, EN / DE text, "snapshot")` with the child's refusal as `cause` and the original message as prefix. Reading again cannot cure a stale captured stamp, so layer `snapshot` is the cure: a fresh capture, with the bilingual retry progress of the churn policy.
- Parent `closures/🟦️.ts`:
  - `recheck`: leaf `touched` is accepted and re-stamped, `moved` is `concurrentEdit("descriptor")`. The ancestor, directory and absence refusals become `concurrentEdit` of the `snapshot` layer (`ancestry`, `roster`, `appeared`) with EN/DE. The directory ctime tolerance now shares `descriptorDriftV1`.
  - Leaf re-checks in `settleLeaf` and the index read, plus the two retirement plan member compares, tolerate a ctime-only move.
- Untouched on purpose: the plain "Prepared graph retirement member changed" and "Retired graph member changed" refusals for a real mismatch (an authenticated plan integrity failure at a destructive step), and the other retirement-phase refusals.

## Tests
- `closures/🧪️tests/🧾️stamp-drift/🔣️.json` plus `🐍️.py` (independent oracle) plus `🟦️.ts`:
  - drift table (`same`, ctime-only `touched`, mtime/size/ino/shape `moved`) checked by TS and by Python;
  - real child: a ctime-only change with the same bytes is accepted (1 attempt); a real edit mid-proof is retried from a fresh capture and succeeds (2 attempts); a persistent mismatch fails with a typed `ConcurrentEditErrorV1` (code `SEMIO_CONCURRENT_EDIT`, reason `descriptor`) after the bounded 5 `snapshot` attempts.
- Updated: `🔁️churn/🧪️tests/🧷️descriptor/🟦️.ts` (ctime flicker is now `touched`; mtime flicker covers the retry); `closures/🧪️tests/📁️census/🟦️.ts` (new ports for the extracted `recheck`).
- Passing with the bundled bun: stamp-drift (2), descriptor (6), members child (2), members (11), census, cohort-controller.
- Not conclusive: `closures/🧪️tests/♻️groups/🟦️.ts` fails under raw `bun test` with "Closed authorizer relative source path required" (raised by `🛠️tools/🔏️authorizers`, outside the changed code). It needs `repo test-file`. Not run, since it triggers builds.
