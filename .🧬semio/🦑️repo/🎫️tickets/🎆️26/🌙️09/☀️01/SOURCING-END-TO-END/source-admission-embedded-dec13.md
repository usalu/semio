# Source Admission Embedded Data

Installer source admission stopped on the host-capacity decision crate at 264,935 bytes. The exact pre-failure total is 102,256 Rust bytes plus its 162,679-byte `include_str!` schema. The source closure already classifies embedded data separately and specifies a 256-file, 16 MiB ceiling; the admission reader discarded that classification and charged data as Rust.

The reader now applies independent bounded read and aggregate limits, retains all bytes in the admitted receipt, treats a path reached both ways as Rust regardless of traversal order, and uses the existing per-file ceiling when rehydrating a previously admitted witness. The same source-count helper determines final authored counts. Cached progress continues reporting all receipt bytes.

A red test reproduced the refusal, then four focused tests passed with a SQLite-backed receipt oracle, both mixed-role orders and the separate embedded byte refusal. Scoped limits passed. The full direct test invocation passed its other twelve cases and failed the one case that requires an issued process Original; the issued-storage witness-rehydration integration was not independently run. An ordinary installer retry is pending.
