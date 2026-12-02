# Browser Core Receipt Binding

The repository stage cache records a `transpile` key whose `inputs.component` is the outer component SHA-256, and records the generated core's SHA-256 and length in the same entry. The stage cache implementation at `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts` derives the entry directory from the recursively key-sorted, compact UTF-8 JSON key and verifies output digests on restoration. The browser artifact manifest itself contains only an owner and file names.

The existing older Office publication has outer receipt digest `f4e8a9cccd62e8782474807701edaecb249444fc6cd898aaf1ce7e5983c66227`. Its stage key hashes to `e97a66e97c0e74555bf578e05a384ad77ddbd95110385c787b654d6ddb464341`, matching both entry and directory. Its `inputs.component` matches the receipt. The browser core's streamed SHA-256 is `b891893a99984568db5357bca62ab586c62c7b6f94c8c511a806b1a43bd0b635`, and its 230061292 bytes match the stage file row. Publication evidence successfully resolves this binding but correctly rejects the old publication because source coverage is stale.

The ticket replay now requires a matching schema-3 transpile entry with the Office base name, matching component, canonical key identity, exactly one matching core row, and matching core digest and length. It accepts any matching stage key, rather than pinning a specific tool or cache key. Missing or evicted entries fail closed. The entry is repository-owned cache metadata, not a cryptographically authenticated attestation; this check does not independently hash the outer component or establish an adversarial trust boundary. The outer file was not independently recovered for this audit.

The ticket provenance audit rejects altered component keys, altered core digest or size, duplicate core rows, and absent entries. The test was observed failing before the gate was added and passing afterward. No build was started.

## Current live source check rejected the older published core

Running `xlsx-replay.py --publication-check` directly exited 1. The published browser core was still `da80cda00eb805f4d3b111c66e15e2168f6bb92436dbe43ad6c9c4ebfc0a94c5`, with the prior verified component, transpile receipt, and 20 registered apps. Its source inventory omitted the three new shared-restore Rust/schema paths and had 13 changed recorded XLSX source paths, including the canonical, borrowed address, worksheet and shared-string work. The managed Office iteration was still active and Chromium had not started. The previous core is therefore insufficient for current verification.

## Input package schema verification

The complete selected input matrix passed in `--inputs-only` mode, with nine Strict selections and eight Transitional. This includes shared formula, rich phonetic and escaped text, array update/fallback/create/clipboard, pool editing, and the Strict Marketplace fixture. The input check does not exercise browser mutations or saved output.

## Office termination and single-build retry

Managed Office handle 54723 terminated with status 1 before publication. Its native report `wTqUj25` records 658 compiled units, zero failed units, and exit 143 on the Wasm pass, during the same host pressure window as the native regression cancellation. The report does not identify a Rust compile error or prove who sent SIGTERM. The previous core was still active and its source check refused it, so no Chromium run was produced.

Once pressure returned to normal with 4,806 MB available, started a single warm Office iteration from the same registered route. It will verify its publication receipt and launch all 17 Chromium cases automatically. No overlapping native retry was submitted because both heavy processes terminated in the same pressure window. The authenticated Hub command continued waiting for the owned graph slice.

## Descriptor emitter cold compile error

The active sequential Office retry reached the registered descriptor emitter build and reported `E0308` in Store durable-group map assembly recovery completion. The live wrapper's `take_acknowledgement_receipt_into` passes `&mut Option<DurableOwnedGroupJournalReceiptV1>` to a coordinator method that now accepts `&mut Option<DurableOwnedGroupJournalReceiptHandoffV1>`. The coordinator stamps the handoff and consumes it on acknowledgement, so changing only the output argument or stripping the stamp would leave the receipt contract incomplete. The live production declarations still disagreed at observation time. Cargo also detected admitted-source drift and initiated its own resnapshot retry, so the Office wrapper remains active. Any next verification needs the corrected host handoff and acknowledgement path and updated caller tests before another build result is treated as current.

The retry then exited 1 after the admitted-source retry settled. The final compiler diagnosis remained `E0308`; the wrapper produced no new Office core and did not launch Chromium. A targeted Store handoff repair is in progress before starting another Office build.

The live Store wrapper and targeted receipt tests subsequently migrated to the coordinator's current funded `acknowledge_handoff_into` signature. That is a live source observation after the failed descriptor build, not a new Office result. The next Office build must compile the corrected dependency and publish before replay can start.

## Funded-receipt retry hit the durable Store source budget

Office handle 2499 exited 1 during descriptor emitter source admission. It reported `semio-os-store-durable-group` with six admitted files and 269,823 bytes against its 262,144-byte boundary. The inner read observed a 42,570-byte map assembly recovery file with only 34,891 bytes remaining in the crate's allowance. `expectedBytes` is null for this budgeted first observation. These numbers establish a crate boundary excess and do not establish that the file grew during that read. No new Office core was published. A structural dependency split is in progress. The previous native and Office type diagnostic was independently superseded by the funded handoff source.
