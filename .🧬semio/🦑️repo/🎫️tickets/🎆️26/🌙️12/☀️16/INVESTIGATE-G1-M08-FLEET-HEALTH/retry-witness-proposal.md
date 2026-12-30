# Retry Witness Proposal

Unapplied, behavior-untested targeted restoration from the digest-verified retained version, against the current local source. It restores the witness field, accessor and original authenticated zero-work calculation while keeping other current lines. It does not restore the historical recovery-child test module or prove compatibility with newer behavior. The five existing call sites and their fixtures require running the appropriate Rust integration test and review after replica convergence.

Current source SHA-256: `2b28ad35e145055a04bb90652a277a2628f4d72fd2a2c621bc0ac50fa00e0c3c`. Retained source SHA-256: `287d1ce91a695d5435cb3de5a6952621f87953249b55f64bbe5dd1b8b87073b0`.

The in-memory candidate parsed with rustfmt. Type and behavior checks remain unrun.
