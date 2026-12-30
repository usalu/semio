# History measurement linkage

The three document pair callers and an existing sealed/headless parity test referenced absent `semio_os_spr::measure_history_sealed`. The history owner now writes through one generic `PackSink` routine for both encoding and measurement. A counting sink returns the exact encoded size without retaining the whole output; the same record ordering, seal decision, commit, and final saved-history limit apply. The SPR facade re-exports the function.

The source preflight read 19 SPR crates with zero refusals; history has 1,725 active lines. A lightweight structural check confirmed the shared writer, sink counting, size check, re-export and existing parity assertions. The exact Rust parity test was submitted but cancelled while awaiting capacity so it would not contend with the coordinator's release and WASI checks. No compile or runtime parity result is claimed here.

## Facade re-export restored again

The later live history owner still contained the canonical counting sink and shared writer. Only the `semio-os-spr` root re-export had been lost; it was restored without replacing the implementation. A facade-level parity regression now exercises the public export against encoded history. The SPR source preflight again passed all 19 crates (history 1,725 lines; channel 3,935). Both the history-owner and facade Rust parity requests were submitted, then cancelled while queued after the capacity ledger reported the hard disk watermark and that a request stood ahead of the release. They did not execute; no new green runtime result is claimed.
