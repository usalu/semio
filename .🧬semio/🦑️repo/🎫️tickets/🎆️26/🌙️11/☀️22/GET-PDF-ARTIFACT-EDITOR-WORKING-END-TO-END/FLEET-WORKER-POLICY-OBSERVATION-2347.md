# Fleet worker-read policy observation, 23:47 UTC

The official workers status call reported at 23:44:54 UTC panicked with `worker read policy number` at the readiness observation reader. The currently authored policy and the reader call sites checked below do not demonstrate a missing or non-numeric key. This is a newly observed failure signature, not proof of a newly introduced source defect or a repaired remote execution path.

## Current source boundary

The source is under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready`.

- `📐️observation/🦀️.rs:11–15` embeds `../🧬️schema/🔣️.json` using `include_str!`, parses it once and looks up `definitions.WorkerReadPolicy.const[key].as_u64().expect("worker read policy number")`. A missing key, null, negative number, fractional number or other non-u64 value at this boundary can produce that panic. The message does not include the requested key. This describes current authored code; the failing installed binary has not been fingerprinted against it.
- The current policy contains `maximumOrigins=512`, `maximumEntries=2048`, `parallelism=8`, `originMilliseconds=1500`, `maximumStatusBytes=262144`, `maximumTimingsBytes=2097152`, and `recentHours=12`. All are valid nonnegative integer values for the observed conversion.
- The literal calls in `📐️observation/🦀️.rs`, `🩺️workers/🦀️.rs`, and `🩺️workers/🪪️enrichment/🦀️.rs` request those seven keys. A recursive inspection of ready-module Rust imports found worker and enrichment as the additional explicit importers of this reader. This static inspection is not a binary-level execution test and does not establish which key the installed process requested.
- At 23:46 UTC the policy SHA-256 was `88ba6d2896d375cda8af6f6f34bb176ffde1ab13af7b0e2c314d8739bcecebf5`, modification time 23:27:45 UTC. The observation reader SHA-256 was `7e89fb58098ef5067049dd31906ae0738874dfc2768fb55e1a43e109835aeab5`, modification time 2026-12-23 13:27:24 UTC. These filesystem times are corroborating context, not a signed build receipt.

## Installed build and earlier failure

`include_str!` makes the JSON part of the compiled binary: a later change to the worktree does not change an already installed reader. No authenticated executable digest, embedded-schema digest, build receipt, full backtrace, or failing lookup key was supplied with this observation. Consequently neither stale installation nor current-source runtime inconsistency is established. Compare the connected server executable to its authenticated build/source receipt and capture the failing key or backtrace before drawing that conclusion; do not infer identity merely from the local CLI binary.

The ticket release record `PAGES-RELEASE-2026-12-26.md` already reports an 18:38 UTC installed readiness-probe panic reading the embedded roster deadline while live source contained that deadline. The 23:44 worker-read panic occurs at a different named policy reader and may share an embedded-policy provenance issue, but no evidence establishes a common cause. Fleet readiness was already blocked before this fresh signature. Local p17ed1 remains the active route.

## Follow-up boundary

After the active release work, retain the installed binary and exact diagnostic provenance, identify the requested key without exposing unrelated process data, and compare its embedded policy and source receipt to the authored schema. A long-term reader should validate the schema-derived worker policy at construction and return a bounded, actionable typed error naming the offending field rather than panic; preserve declared policy limits and provide missing, wrong-type and valid-policy fixtures. No product files, binaries, or runtime settings were changed for this observation.
