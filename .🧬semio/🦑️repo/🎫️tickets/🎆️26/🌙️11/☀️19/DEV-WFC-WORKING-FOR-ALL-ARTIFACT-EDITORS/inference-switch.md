# 💡️ Switch of the wfc solve inferences to the new interface (23 December, 07:00)

The framework removed `INFERENCE_ARTIFACT_PACK_BASE64`, `ArtifactDocumentPayload` and `settled_snapshot`. The host now sends the
artifact's snapshot pack beside the request (`INFERENCE_ARTIFACT_PACK_MEMBER`, `field: ""`), and the request holds only what
a caller types: `seed` and `checkpoint`. A guest implements `semio_plugin::RetainedInferenceJob` (`admit`, `turn`, `cells`,
`partial`) and publishes it with `semio_plugin::retained_job_inference_service::<Job>(metadata)`.

The author on g1-m14 has finished versions for wfc3d, bitmap, wfc2d and grid2d. grid3d's host file there still uses the old
interface; its schema, editor, viewer and unit tests are already changed.

## How each editor takes it over

1. List the differences: `python3 "$T/list-differences.py" g1-m14 "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/<artifact>"`.
2. Read them: `printf '%s\n' <paths> | SHOW=400 python3 "$T/read-from-origin.py" g1-m14 <own scratch folder>` fetches the files
   there (checked by digest) and prints each diff against the file here. It changes nothing in the tree.
3. `older here`: take the author's lines, but keep every change made here since. `newer here`: keep ours, add only what the
   switch needs. Never replace a whole file that also holds our work (pins and restrictions, packed rows, labels, large grids).
4. Everything around the job belongs to it: host inferences and their tests, `🧬️schema/💡️inferences/🔣️.json`, the subset root,
   viewer, editor assembly, `Cargo.toml`.
5. Keep our own rules: a solve reads the whole document including restrictions; a checkpoint resumes the same document and seed;
   partial results name decided cells only; every refusal has an EN/DE text.
6. Search the artifact for `PACK_BASE64`, `ArtifactDocumentPayload` and `settled_snapshot`: nothing may remain.
7. Then the short check (`check --workspace --all-targets --keep-going`), not the full tests.

## 🧪️ Test of the service (every editor)

grid3d has the first test of the new service in its host inference unit tests; follow it. Cover, over one small example:
`admit` reads the document pack with its pins and restrictions; a given `seed` replaces the document's own and the same seed
gives the same result; `partial` names decided cells only and grows; `cells` counts solved of all open cells; a checkpoint
taken from a run resumes to the same result; an unreadable pack is refused with a named error.

## ▶️ Order from 07:10

The faster engine is in the shared tree since 07:00 (identical results; a solve finishes in fewer turns, one unit changes at
most one cell). A clean short check may now be followed at once by the full tests: `check … && test …`.

## 📏️ Two rules for every editor (07:20)

- The 512 KiB limit of `partial` counts text as JSON writes it (quotes, backslashes and control characters take more bytes).
  wfc3d's `WFC_3D_PARTIAL_MAXIMUM_TEXT_BYTES` with its test of 600 quoted ids is the example.
- One test drives a whole run through `RetainedInferenceJob::turn` until `Complete`, sees `Checkpoint` on the way when the run
  is long enough, and gets `Refused` for a cancelled run; the bytes of `Complete` decode to the result schema.

## ⏱️ Round trips of the solve service (09:20, for grid2d, wfc2d, grid3d, wfc3d)

bitmap has the law `a_whole_solve_grant_settles_the_genesis_inference_in_a_bounded_state_walk`
(`🧪️tests/🧫️fixtures/💡️inferences/⏱️relay-crossing-grant-law.json`): under a grant that covers the whole solve, the job returns to
the host at most 48 times and takes at most twice the time of the headless native solve. A crossing ends on the grant, a
lossless outcome or the terminal, never on a preview, because `turn` drops previews anyway. After the switch bitmap took 2,003
crossings. A change of its host job at 09:05 did not help (still 2,003 at 09:57), so the cause is looked for in the engine; the
engine agent fixes it once for all five. Add the law with its fixture, but wait for the engine before changing the job.

The other four stage a preview by time and unit count (`preview_due`, `PARENT_PREVIEW_*`) and return for each. Add the same
law with its own fixture, fix the job where it fails, and keep previews for the editors' live runs untouched. Do it after your
full tests are green, before the shared build.

## ⏱️ Round trips: what the engine agent measured (11:50)

The engine needs no change. With its defaults, a 24×24 solve with 256 patterns under a whole-solve grant returned 1,347 times:
one first preview, six intermediate checkpoints and the commit, almost all of it paging checkpoints out. With
`with_terminal_publications()` it stays within 48. The switch also drops intermediate checkpoints, so use it only where nobody
reads them: headless solves (`solve_with_clock`, `solve_with_job`). The served job (`RetainedInferenceJob`) keeps its
checkpoints, because a caller resumes from them. The law of 48 therefore drives the headless path.

| Editor | Place in `🔨️modules/🏠️host/💡️inferences/` | Change |
| --- | --- | --- |
| wfc2d | `🦀️.rs`: child `WfcJob::new` (about 461), restore `take_job` (about 587) | terminal publications on the headless path |
| grid2d | `🦀️.rs`: child (about 342), `take_job` (about 542) | same |
| grid3d | `🦀️.rs`: child (about 395), `take_job` (about 564) | same |
| grid3d | `🦀️.rs`: `encode_one` (about 431, called about 666) | `encode_turn` that loops while the grant reaches, as in bitmap |
| wfc3d | `🧮️job-core/🦀️.rs` child (about 75), `🔁️job-lifecycle/🦀️.rs` `take_job` (about 56) | terminal publications on the headless path |
| wfc3d | `preview_due` (`🧮️job-core` about 128, called in `🔁️job-lifecycle` about 87) | count units only on a spent turn |
| wfc3d | `encode_one` (`🧮️job-core` about 310, called in `🔁️job-lifecycle` about 160) | `encode_turn` |
| bitmap | none | done |
