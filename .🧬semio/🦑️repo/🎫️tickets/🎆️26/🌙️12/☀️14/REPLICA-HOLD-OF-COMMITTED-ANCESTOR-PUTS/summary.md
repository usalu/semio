# Replica: Hold of Committed-Ancestor Puts

Implements `26/11/22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/replica-committed-ancestry-guard-1214.md` (root cause only, the three files are not restored).

## What changed
- **Schema** `🎣️tiers/🧬️schema/🔣️.json`: `AncestryPolicy` (`enabled`, `maxCommits` 256, `paths` 4096, `refs` `["refs/heads/main","HEAD"]`), `AncestryCase`, `GitBlobCase`; fixture tables `ancestorPuts` (9 rows, built from the real incident blobs) and `gitBlobs` (6 rows, ids named by `git hash-object`). I added `refs` because this checkout has no `main` ref (`HEAD` is `refs/heads/🐙ueli/⛳wip`). The first ref that resolves is used.
- **Pure verdict** `ancestorPutVerdictV1(head, sha256, base, blob, ancestors, reassert)` sits next to `ringVerdictV1` in `🎣️tiers/🟦️.ts`. It returns hold when the put is not the head, its traced base is not the head, its git blob is a committed ancestor, and no reassert is set. The git blob is passed separately because the replica ids content by sha256, while git ids it by SHA-1. Also new: `gitBlobIdV1`, `gitBlobIdOfFileV1` (streamed), the `PathAncestryV1` interface and `ANCESTRY_POLICY_V1`.
- **Ancestry source** `gitPathAncestryV1` in `🌿️git/🟦️.ts`, reached through the shared pinned git runner:
  - It makes one `git log --raw -n maxCommits <tip> -- :(literal)path` call per path and maps each blob to the newest commit that held it.
  - Results are cached per path and cleared when the resolved tip moves.
  - It returns nothing (and writes nothing) when the worktree has no `.git`.
- **Replica**:
  - New injectable option `ancestry`. The default is `gitPathAncestryV1(worktree)`.
  - New event `held-ancestor`, added to the event schema and to the CLI text (en/de) in `📖️texts`.
  - `ContentEventV1` and the history now keep the `reassert` marker.
- **Materialise** `🔁️replica/🛬️materialise/🟦️.ts`: `heldAncestorV1` runs before the lose/older-copy decision, so it also covers the incident shape where the mtime-based older-copy verdict would have overwritten the file.
  - `tracedBaseV1` follows the chain of bases through the path history. A lagging tree whose put chain reaches its local content is therefore not held.
  - Git is asked only when the traced base is not the local content.
  - On a hold it writes a `held-ancestor` row to `.cache/f/held-stale.jsonl` with the commit, says `held-ancestor`, and keeps the file. It then makes the held put the known state, so `follow:publish-kept` republishes the newer content on top and the fleet converges.
- **Rust twin** `🎣️tiers/🦀️.rs`: `ancestry_policy`, `git_blob_id` (uses the in-house SHA-1 of `🧷️packgate/🧾️objectsum` via `#[path]`, no new dependency), `ancestor_put_holds`. Two lint warnings in `objectsum` (`Reader<'_>`, `&mut u64::MAX`) are fixed at the source.
- **Python oracle** `🎣️tiers/🧪️tests/🐍️.py`: blob ids are checked against `git hash-object --no-filters --stdin` (the third-party reference) and against `hashlib.sha1`, and the verdict is re-derived independently.

## Tests
- `🎣️tiers/🧪️tests/🟦️.ts`: 351 pass (ancestry and git-blob vectors, policy). Three pre-existing `toBe(row.verdict)` typing errors from another in-flight edit were fixed with `as never`.
- Rust `committed_ancestors_and_git_blobs_follow_the_shared_vectors` and `rings_and_jumps_follow_the_shared_vectors` pass.
- `🐍️.py`: 132 vectors, 0 mismatches.
- `🔁️replica/🧪️tests/🧬️held-ancestor.ts` (2 pass):
  - It replays the blobs of `01324745f808` (snapshot), `4061a9d158ad` (base64) and `c2477fa4da59` (interaction) over the content `HEAD` holds, one blind and one on a foreign base.
  - For each blob it asserts that the file is unchanged, that `held-ancestor` names a commit whose tree holds that blob, that the held row is written, and that the fleet manifest head is back on the newer content from this replica.
  - A deliberate revert written on the head applies.
  - Inside a source snapshot the test reads git history from `SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT`.
- Regression: 14 replica test files, 238 tests, all pass. Typecheck of the 8 touched files: 0 errors.

## Not done
- The Rust replica engine (`⚙️engine`) has no git-ancestry apply path; only the tiers twin mirrors the verdict and policy, as for the ring.
- A peer still on old code keeps applying such puts. The guard protects every machine that runs this code.
