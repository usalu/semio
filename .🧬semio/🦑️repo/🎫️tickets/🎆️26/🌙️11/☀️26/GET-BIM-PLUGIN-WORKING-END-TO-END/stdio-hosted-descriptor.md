# Stdio BIM hosted descriptor

The native two-target run passed both IFC round-trip tests and three of four registered-surface tests. The fourth compared the assembled four hosted rows with seven rows in the committed descriptor: the `s.stdio.ifc` / `stdio.ifc.2x3` / `stdio` tuple occurs four times. The live descriptor is byte-identical to the held input. An independent Node JSON check confirmed seven rows, four unique, and that exact fourfold duplicate.

Current `host_foreign_surface_kinds` in the authoritative plugin registration deduplicates hosted rows by kind and schema; plugin assembly invokes it before returning the manifest. The test was strengthened to assert uniqueness independently for both assembled and committed rows, while retaining exact equality. Its Rust syntax passed; the changed test has not run.

Regenerate the authored descriptor pair through the supported owner route when capacity permits:

```sh
repo ./📜️script.ts components describe stdio-bim --profile prototype --facet model
```

This must update both `🔣️.json` and `🛂️.descriptor.semio` as one canonical pair. Then rerun the two native stdio targets and record their exact source and descriptor receipts. No descriptor was hand-edited and no competing build was started.

## Actual native test outcomes and regeneration

The sealed Cargo run completed its build and executed both binaries. IFC round-trip passed 2/2. Registration passed 3/4, with exit 101 for the combined run due to the hosted-kind comparison. The runtime declares four distinct rows and the committed JSON contains seven, including three extra copies of the IFC2X3 tuple. The committed activation events already list IFC and BCF once each. The authoritative repository describe command has started to regenerate the committed JSON and packed descriptor. Test acceptance still requires the regenerated files and a fresh run of both binaries.

## Independent check of the committed descriptor pair

The repository’s strict semantic pair verifier rejected the committed JSON and packed descriptor before regeneration. The old pack decodes and re-encodes to its exact original bytes. After normalizing both forms, the only cross-format difference is `manifest.label`. The JSON uses the localized `native` and `reuse` maps with English and German entries. The old pack still uses a plain `Stdio BIM` string. Both forms contain the same seven hosted-kind rows, including four identical IFC2X3 rows. Runtime assembly returns four unique rows.

- JSON SHA-256 `f6ded4331af3f9dda6521075046304e810cacefd8d1925fd364c58843b9e7dc7`
- Pack SHA-256 `f76c4401783e2a3fade56bc3e2eb46a7eb96f672fc2ce050f0b1a3269ef3fb69`

The running canonical generator verifies the pair before publishing it. Acceptance also calls the shared strict pair verifier on the committed bytes, asserts four exact hosted-kind tuples and two activation kinds, and repeats both Rust suites from a new sealed capture.

## Independent IFC4 fixture round trip

IfcOpenShell 0.8.4.post1 parsed each source fixture in the integrated seal, agreed with its contracted bytes and entity count, and preserved the entity identifiers and types after independent serialization and reparse.

| Fixture | Bytes | Entities | SHA-256 |
| --- | ---: | ---: | --- |
| `tessellation-with-individual-colors.ifc` | 2593 | 32 | `3ab1290207d8538da9d8ebc14826b769eeb79fce7d75aaa85c35ed7a5a8dbd92` |
| `column-straight-rectangle-tessellation.ifc` | 4594 | 26 | `58bb9b2cae96edf2c368de95f526650f3f282e4e7fc37c0065c501bdbeed00a1` |
| `polygonal-face-tessellation.ifc` | 4203 | 52 | `a76afccde57b9c5e21d797352beb309106037fcaed261ce61fbee413c9460bea` |

## Fresh emitter publication

The warm retry rebuilt the emitter through the normal live-workspace prerequisite. Cargo recorded 585 artifacts, with 555 already fresh. The published executable is 15,238,696 bytes. Its independently streamed SHA-256 `0d5dc5c2fb8642fa242689510539bd1f2c3f1cd5322d9203723f56270d540fbc` matches both the executable row and file row in the published compiler index. The compiler receipt reports status zero and names the live repository as its working directory. Descriptor emission from the selected stdio component and the final registration tests are still pending.

## Local stdio fallback

After repeated upload and queue timeouts, the stdio Wasm guest again plateaued at 210 compiled units. Its scheduler request was cancelled and confirmed terminal with exit 130. The replacement uses the same canonical descriptor command, prototype model facet, one local Cargo job and a 2 GiB outer reservation. Remote execution and the fleet unit-cache tier are disabled for this run, and the local unit cache and published emitter are retained. The retry received its 2 GiB grant and opened the published emitter for validation. The live process confirmed one local Cargo job and both remote switches disabled. The freshness check then found three changed source files, including the Store owner's lifted initialization operation, and rebuilt the emitter. It emitted 585 compiler artifact records, 556 fresh, and published a new 15,261,208-byte executable. The independently streamed SHA-256 `7e16e04274f0857ec418a780b6cc30a30a7089a80134814e1d413c129f1f671d` matches both the executable row and file row in its compiler index. The successful compiler receipt names the live repository. The stdio guest then entered workspace selection with the local-only settings. The independent WGPU build continues on its existing verified source.

## Canonical emitter audit

The prototype command describes the staged guest once and decodes one `PackageDescriptor`. The emitter derives both output files from the same `ToValue` result. The driver rereads those bytes and verifies canonical encoding and semantic equality before publishing the pair. The guest builder deduplicates hosted foreign kinds by ID and schema. Compare the newly emitted tuples independently and run the strict registration suite to establish freshness. The native retry was subsequently stopped during its emitter prerequisite to preserve the running stdio job’s emitter generation. The repaired driver pins the emitter for subsequent builds.

## Measured stdio linker admission

The local model build completed 668 compile units and reused 375 before reaching the final `semio_hub_stdio_bim_component` Wasm unit. The assembled library reached 4,131 MiB on the 16 GiB worker class, over the 1,536 MiB library budget. The driver requires roughly 6,144 MiB for the final component and holds it during memory pressure. At the two observed admission checks, the host had 3,640 MiB and 5,384 MiB available. The process is still alive. The production component manifest offers no narrower feature selection with the same registration surface.

## Local final-link refusal and distributed retry

The single-job local run completed 668 compile units and reused 375 before the final component link. After 2,706 seconds in the broker queue, the final Wasm unit exceeded the 45-minute physical admission deadline. The broker reported 2,283 MiB of usable headroom against its 6,144 MiB estimate. Cargo exited 101 and the descriptor command exited 1. No component was staged and no new descriptor pair was published. The compile-memory ceiling is configured as reporting policy. The fatal error came from physical admission. The retry keeps the shared cache and the same prototype model command with `SEMIO_OFFLOAD=distribute`, which prioritizes expensive Wasm finals for workers that can admit them. Earlier fleet attempts encountered signed-upload and queue deadlines.

## Distributed retry emitter publication

The distributed retry found seven changed emitter inputs on the live source. Its rebuilt 15,238,696-byte descriptor emitter has SHA-256 `c126e7c0bd4b16ab6ccf924e008d2f7abcde276f0dea8b8d06cae68c41f470e0`. The raw bytes, retained executable row, compiler file entry and successful compiler receipt verified independently. The compiler receipt contains 585 units and names the live repository. This verifier covers the emitter executable. The stdio guest and the generated descriptor pair remain pending.

## Held-lane retry after a shared source edit

During the distributed stdio guest build the compiler witness disagreed on `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🔺️diff/🦀️.rs`. The canonical driver automatically started a new pass in its held lane. The original pass had completed 561 unit compiles and reused 399 at the retry boundary. No descriptor was staged from the first pass. The fresh pass reuses compatible cached units and keeps the selected emitter pin. The native playground is building independently from its own consistent seal.

## Held retry final-link refusal

The held pass reached the same final Wasm link. The broker refused it after 2,710 seconds in the physical queue. The distributed descriptor command exited 1 after reporting 1,269 compiled units across its passes and 559 reused units. It staged no component and published no descriptor. The durable compiler report names 4,106 provenance files and 9,283 MiB of provenance. The compatible unit cache remains available. A further link requires real local headroom or a qualified worker.
