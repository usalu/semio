# Where the import path moves pixels in small steps (read on l2n, nothing built or measured)

| Stage | Unit | Verdict |
|---|---|---|
| Base64 decode | runs, sized by fuel | fine |
| PNG inflate, filter, pixel conversion | batched runs (`📷️png/📥️decode/🏃️batch`), 1024 actions a turn under Raster's preparation grant | no single pixel step; the action budget, not the compute, bounds it |
| Colour conversion, content hash | 4096 pixels / 32 KiB | fine |
| **Re-decoding the edit's bytes** (`…/publication/📥️lifted/🧵️operation-wire/🧳️receiving/🔢️binary`, `step_batched`) | **two parser actions per byte** for paged bytes, about 268 copy bytes billed each | the large one; `batched-receiving-on-l2n.patch` (in the 21:10 freeze) gives these bytes runs of up to 4 KiB and fixes it too. That the import publication takes this receiver I did not confirm |
| Writer (`🧵️operation-wire`, `OriginalOperationBytes` and the edit writer) | 64 bytes an action | `wire-fragments-on-l2n.patch` (next build): 1024 |
| Canonical JSON of the edit (seal, hashing) | base64 text in 64-byte fragments, several passes | not changed; the next candidate if import stays slow |

So the 10 s for 1000×1000 is not explained with certainty. With the byte runs in the build, measure again before going further.

`wire-fragments-on-l2n.patch`: `ARTIFACT_OPERATION_FRAGMENT_BYTES = 1024` for both writers' buffers, and the encoder's payload phase copies up to the grant instead of 64. Uncompiled; dry run clean; tests that pin 64-byte fragments may need their figures.
