# Part-21 escape state WC

WC stages one writer source under `🗑️generated/wc/tree`, based on WB; SHA-256 `41afd455351e108a6dd791082d81e9f92482d783235e7be1ab6ef5eeb5edd937`. It separates the existing string escape traversal into bounded owned offsets, mode and phase (`Part21EscapeState`), with each step reborrowing a string. The normal borrowed cursor uses this same state and algorithm. State is private: by itself it cannot authenticate that a different string is not supplied and therefore is not a source-bound public reattachment API.

A future row owner must retain and validate the exact instance lease/generation and bounded node path before reborrowing the same string for each turn, and separately fund and retain its output and handle cancellation. The current row cursor still borrows its instance and is not reattachable; this stage does not mount a cold consumer.

The existing nine language-neutral escape vectors passed independent legacy transcription and pinned IfcOpenShell 0.8.4.post1 round trip (run `20261212T053737027Z-16264-4f5z1w`). Rustfmt passed after the final test addition (run `20261212T053757232Z-16649-q3t3ag`). The authored Rust test checks resumed per-step state against literal expected outputs but was not compiled or run; the external oracle does not execute Rust. No Cargo build was started.
