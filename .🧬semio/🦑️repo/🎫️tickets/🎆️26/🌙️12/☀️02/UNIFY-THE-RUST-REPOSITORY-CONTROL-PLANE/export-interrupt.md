# Interruptible Repository Export

The public Rust export now uses the native process cancellation guard for collection, snapshot encoding and Store append. It reports the active phase and bounded progress on stderr in the selected language. Success retains the original JSON on stdout and an interrupted operation exits 130 with empty stdout.

The filesystem context checks cancellation during the source inventory and between bounded file reads. The export moves its collected records into the existing snapshot encoder and checks the signal before sorting, while hashing and while naming events. Append observes the same signal during existing log replay, staged recovery reads, checksum validation and 64 KiB writes. Once a new stage has been published, cancellation rolls back the owned batch and drains the rollback before returning. Successful commit retains the completed batch and prints its receipt.

## Physical process tests

The old public binary completed an isolated seed export and lacked the new collection checkpoint. The frozen candidate `7b5b109571669ff7a3a2a331892cb18db3c6c3a38b9ad67dd7550205ee44ff03` used that same committed prefix and a fixture with 5,000 additional source files. The test sent actual SIGINT to each public process at the corresponding bilingual progress event.

| Interrupted phase | Signal to exit | Log after exit |
| --- | ---: | --- |
| Collection, English | 1.06 ms | Exact committed prefix |
| Encoding, German | 1.39 ms | Exact committed prefix |
| Append, after the first 64 KiB write | 7.22 ms | Exact committed prefix and no stage files |

Each process exited 130 with empty stdout and a cancellation message identifying the phase. The append retry completed with 10,104 events, a verified contiguous sequence, valid per-record checksums and snapshot SHA-256 `59e79100bbe749d705853e4828d33cef58a1b08e5b21a1e80aaab9b0bab6a6cb`. Python’s JSON decoder and SHA-256 independently verified the bytes. A public predecessor run on the same resulting source produced a byte-identical complete log. The selected-root regression also passed tree and export parity from both working directories.

The Events crate passed 13 tests including cancellation when replaying existing history, a partial-write rollback and staged recovery. The locked physical source envelope passed on macOS ARM64, Linux ARM64 musl and Windows x64 MSVC. The signal measurements used macOS and a private single-writer event log. The existing Store contract does not serialize competing processes targeting the same log.

[Selected materials](export-interrupt-materials.txt) · [Physical process fixture](verify-export-interrupt.py) · [Exact subject receipt](🗑️generated/routes/export-interrupt-subject.json) · [Interruption and retry receipt](🗑️generated/routes/export-interrupt.json)
