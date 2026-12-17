# Raster Clipboard Receipt Audit

Public run 20261213T103909516Z-95017-b1ukvz reports completion unconfirmed and retained clone byte progress overflow. The exact error originates in RetainedCloneProgress::checked_add when usize copied_bytes addition overflows; WebAssembly uses 32-bit usize. The message alone does not establish whether an oversized receipt or cumulative repeated work caused it.

The CopyImageWork coverage run requests usize::MAX minus its source index, but SelectedImageWork caps the resulting run by row length, 1024 pixels, available work and demanded copy bytes before reporting progress. The crop rank reports its funded rank-observation demand, not that sentinel. The Copy work with_original_effect and receive_original_retained_work pairing matches the existing export pattern. These observations do not identify the failure phase.

A discriminating diagnostic is to record the operation phase and both copied_bytes operands where checked_add returns this refusal, as well as the current grant and cumulative receipt. This distinguishes a single excessive receipt from an unbounded repeated stage and identifies the next concrete source seam.


## 6179 geometry continuation

The 6179 held compiler receipt confirms the geometry metadata source SHA matches the staged incremental implementation. Its real wasm32 original construction quote, measured in 20261213T110611367Z-13383-m6gkx9, is 20 work and 6726 copy bytes, or 29 work and 11014 copy bytes with original-return refresh; the producer log reports 254 work at earlier stages. The runtime producer trace is capped before phase 8, followed by retirement in phase 8; it does not identify a metadata subphase or primary refusal. The terminal interactive-job.worker-continuation code wraps an OriginalTurnFailure, whose primary kind and message are needed before attributing a cause. No product edits were made in this investigation.


The terminal completion probe 20261213T110709231Z-13860-816dm9 identified the primary geometry error: InvariantViolated, construction requires its original empty candidate. Geometry has been changed to a single direct, exact-capacity allocation under original source effect authority, followed by ordinary retained receipt settlement; the incremental formatter and paid retirement remain. Edition-2021 wasm execution passed two focused formatter and allocation tests in 20261213T110914720Z-15173-02solo, including denied capacity, exact 512-byte birth, duplicate-birth rejection, and finite extreme geometry. The mounted continuation and close remain to be verified in the next public candidate.
