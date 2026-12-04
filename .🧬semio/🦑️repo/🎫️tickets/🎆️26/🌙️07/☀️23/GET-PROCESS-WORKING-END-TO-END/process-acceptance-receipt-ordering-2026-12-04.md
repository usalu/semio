# Process acceptance receipt ordering

The mounted Viewer reader now waits for the native producer’s `complete status=0` marker before opening `viewer.json`. The real producer writes its report and finishes the archive preflight before writing the marker. In a reproduction with a partially written JSON file, the old reader raised a JSON parse error. The new reader waits through both the partial and the complete uncommitted report, refuses a failed producer and verifies both archives and their JSON after success. All four Viewer controller tests and the independent mounted receipt validator passed.

The cold controller now rereads the component-pair receipt after it observes the publication controller’s terminal marker. A deterministic filesystem interleaving reproduced a false failure when publication and the grouped Firefox terminal marker appeared after the first receipt read. The new reader accepts the completed pair and still fails immediately if the controller ended without publication. All seven candidate custody tests passed.

The three replacement V9 companion controllers took custody while publication and native Viewer remained pending. The Viewer, Chromium and cold replacements held live claims under the `-receipt` tags. The superseded processes had no children and were stopped only after verifying their replacements. Compilation, source capture custody, grouped Firefox ownership, native archives and the dev launcher continued in their original sessions. These checks cover receipt handling. The actual browser and cold outcomes still require the published pair.


## Cold law capacity wait expired

The retained V9 cold controller recorded cold-laws status=1 and an empty law list. The managed child timed out after 3,600 seconds, with its last reported stage at door.capacity. No matching native test child remained after the controller exited. The same candidate is now queued under full-d1204-cold-mesh-v9-admitted, with a 43,200-second owned command budget. Both genuine cold application laws and the exact custody checks are still required.

## Current controller checks

Re-ran the portable source-provenance fixture, the seven Chromium controller tests, and the six two-client Python tests through the pinned Python tool. All passed. These checks cover path normalization, source mutation and receipt mismatch refusals, Chromium phase ordering, and collaboration receipt handling. The real five-component browser activation, mounted Viewer archive results, and two authenticated client journeys still require their live receipts.

## Live prerequisite identities

The controller audit matched the active material and Firefox tags to their actual process arguments. Mounted Viewer consumes that Firefox terminal and the native runner tagged viewer-archive-partition-d1204. Chromium watches those same Firefox and mounted Viewer tags and then attempts its independently verified preview. The held V9 Process and Robotic pair has a successful publication terminal. The native archive run and material publication still owe their own terminals.

## V9 native cold compilation

The original admitted V9 cold controller progressed from source admission into actual Rust compilation. Its log shows two later compiler starts for the schema registry and replication retained diagnostic, and a live rustc child was observed. The native laws have not yet produced a verdict. The V10 publication guard watches this controller’s actual terminal, which is issued after the final custody verification.

The Warden sent SIGTERM to V9 Cargo PID 81940 during critical compressed-memory pressure. The event reported 7,086 MB for that workload. The cold controller stayed live and entered its existing managed recovery, which requires 300 seconds of calm memory before readmission. No cold law or controller terminal has been recorded. V10 Process Cargo remained live in its distinct raw artifact target. The exact publication guard stays in place.

The managed V9 cold recovery subsequently spawned a new live Cargo child and resumed native compilation without a manual restart. Its jobserver environment uses FIFO authentication and reports one Cargo build job. The named cold laws and final live-publication custody check still owe their verdicts.

A real V9 cold-build compiler growth request was granted for semio_plugin_actor_input_decoder. The governor admitted 101 MB after 29 seconds, bringing its total allowance to 1,725 MB. This is a compilation-stage observation and does not establish a cold-law verdict or a dev-server grant.
