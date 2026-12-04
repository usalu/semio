# CAD Native Receipt Recovery

The g1-m06 paid-root native lane reached Cargo and the parent reported exit 1 for sender snapshot `sha256:1d448c593074`, worker snapshot `sha256:604057b90ba6`, and the `cad_editor_commands_lanes` test. Its final structured result was consumed by the parent output filter, and the unified execution session has closed. No terminal compiler diagnostic is retained in the available parent output.

The ticket file `🗑️generated/cad-root-read-owner-remote-only.log` is an earlier operation with source snapshot `sha256:3095e8dbf812`: it was refused before the compiler because instance-app exceeded its source byte boundary. It is not evidence for the later compiler attempt.

The g1-m06 replica view and segment files and the local phase ledger did not reveal the later source digests or lane name. Scheduler implementation retains completed operations in memory for 60 seconds and only caches an ActionResult when its exit code is zero. Stream chunks are keyed by a request nonce; the available source snapshot identities do not determine it. No exact cause has been recovered from those sources. A future focused run must retain its entire structured terminal result and raw output; do not infer a product defect from exit 1 or treat the old admission refusal as the later error.
