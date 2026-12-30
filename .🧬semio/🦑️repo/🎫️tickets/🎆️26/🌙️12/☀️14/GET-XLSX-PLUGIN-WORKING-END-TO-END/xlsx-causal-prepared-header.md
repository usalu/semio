# Causal prepared header build failure

Native run 20261229T133816007Z-65333-ttv4ak on b1bc428d4374 failed with E0425 for prepared_header::matches_prepared and prepared_header::edit_prefix in the causal AtomicBackboneSender. The terminal run reported its 2371 inputs matched live at completion; both missing references were still present during this investigation.

Restored these two bounded sender operations in prepared-header.rs, using the existing canonical tag, two-byte bounded ULEB length and receiver UTF-8 byte limit. Added an in-module fixture and length-boundary test. Live SHA-256 after readback: e68431760a27f58fe814cba290e1faa03db82481481329d47832537dae2a9687. A separate Node Buffer check matched the positive language-agnostic fixture. The isolated Rust test was submitted through repo but queued behind machine capacity and was cancelled to avoid competing with existing jobs; neither it nor the full Cargo build was executed. Full compile and in-module tests remain required.

## Isolated Rust check

Managed run `20261229T141130702Z-86910-jn1063` compiled the two exact production function definitions on stdin using the repository-pinned Rust toolchain. The harness supplied a minimal byte-source trait and error type and did not compile the containing crate. Two tests passed. They compared the sender with the shared wire fixture and exercised truncated and mismatched tags, 1-, 127-, 128-, and 256-byte lengths, multibyte UTF-8 byte counts, empty identifiers, and the next over-limit identifier. The inspected module SHA-256 was `e68431760a27f58fe814cba290e1faa03db82481481329d47832537dae2a9687`. The current full native suite remains separate.
