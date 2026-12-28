# Browser model selection and byte-file custody

The browser file-open effect for model commands now handles independent models in picker order. A glTF document and its selected BIN or PNG/JPEG companions form one self-contained GLB at the model’s position in that order. A companion selection requires exactly one glTF primary. Ambiguous selections produce the existing malformed-model refusal. Cancellation stops dispatch and progress remains monotonic through conversion and file reading.

For commands with the byte-file marker, the file-open effect now accepts a staged URL only from the same live selection. An identical second model in that selection can share the handoff and still reach its own command. Another selection cannot supply that URL through its staging transaction. Clearing a selection removes its local handoff authority and releases the unsubmitted pins. This proves the picker-to-dispatch invariant. The current Block release still needs a registered stored-mesh action with authorization at mutation publication and durable document custody. Native picker and stored Puzzle member ingestion remain separate integration work.

## Verification on December 28

- Both mixed-selection regressions reproduced in the browser effect harness before the fix, run `20261228T144105018Z-56275-hvnj2l`.
- The browser effect and converter run passed 128 tests across four files, including standalone multi-selection, mixed selection, ambiguous glTF primaries, two independent imports sharing a stored model and cancellation during companion read. Three.js decoded the resulting GLB geometry against the shared glTF format fixture. Run `20261228T144320476Z-83455-kufo0h`.
- The staged byte-file suite passed all four cases, including cross-picker rejection, same-selection duplicates, abort cleanup and exact 40 MB readback. Its BLAKE3 oracle independently computes the root. Run `20261228T144238447Z-75131-jelkhz`.
- The existing Pages proof remains in `/Users/ueli/Documents/blocks.semio-tech.com` with release receipt `bf9d8f8a937ff433015f7c27f033c3f49408ee0cff904810f94748e764601f56`. At 14:42 UTC all managed producers were alive and the Block guest was still waiting for its initial memory grant. The mounted Block candidate and Puzzle consumer verdicts are pending. Runs `20261228T144151996Z-65628-rwhzi3` and `20261228T144330433Z-85440-k32eg0`.
