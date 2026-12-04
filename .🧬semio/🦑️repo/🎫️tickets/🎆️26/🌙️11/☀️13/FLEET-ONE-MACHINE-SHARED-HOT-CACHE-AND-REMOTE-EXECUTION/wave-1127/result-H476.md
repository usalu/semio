ready to land: /Users/ueli/semio-wave-sp/1201/H476/stage (READY; stacked on H464; 3 base files edited + 2 new)

# Result H476: the H464 seal port is wired at the graph loader

## Change
- New `🕸️graph/🚪️admission/🔏️seal/🟦️.ts`: `contentDigestV1(read)` (sha256 hex of the file bytes, `undefined` when unreadable, so the owner is admitted conservatively) and `createForeignReadSealV1(digest)` returning `{seal,record}`. `record` takes each observed owner's facts and keeps them as declared owners; `seal.produced(file,owner)` is true when H458 `producerIndexV1` over the owners observed so far lists a task of `owner` as producer of another owner's task (generated dependencies). A producer not yet observed answers false, but its generated-dependency task edge admits it anyway.
- `📥️load/🟦️.ts` (`loadBuildGraphAttemptV1`, the only production caller of `closeBuildOwnerAdmissionV1`, reached by `loadBuildGraphUnpinnedV1`): one seal per attempt, digest = observed read `observation.observedFs.readFileSync(join(root,file))` (so the read stays an observation row), every inspected facts object is recorded, `budget` stays `undefined`, `seal` is passed as the last parameter.
- `🔐️authority/🟦️.ts`: `graphAdmissionFormatUrlsV1` lists the seal and budget modules, so a remembered admission is re-keyed when the seal logic changes.

## Tests (bun, overlay copy of H464, nice 10)
- `🔏️seal/🧪️tests` (2 pass): production-shaped load (app + 3 dependencies + generated owner + 600 foreign reads): legacy closure over 600, sealed closure 5 owners + 1 unreadable file (lib001 admitted), 599 sealedFiles with digests, generated producer kept, targets equal legacy; the producer index flips `produced` only after the producer's and consumer's facts are recorded.
- Also pass: H464 sealed-reads (3), H458 budget (4). `admission-memo` test cannot load in the overlay (`typescript` absent, environment).
- tsc --strict on the seal module, its test and the loader: no error in the touched files.
- Not run: `repo land check`, whole suite, a live graph read (load 50+).

## Honest limits
- `produced` is owner-level (an owner that produces anything), not file-level; conservative.
- The loader line itself is covered by type-check and the existing wiring test only; no fake-observation test drives `loadBuildGraphAttemptV1`.
