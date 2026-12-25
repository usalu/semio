# Limits lane (24 Dec 2026)

No cargo and no app build ran. All Rust here is uncompiled and untested (`rustfmt` parsed the files). No TypeScript type check ran.

## 1. Photos up to 64 MiB: NOT DONE

The 8 MiB limit is unchanged. Raising the constant would not work, from reading the code (not run):

| Hop | Bound |
|---|---|
| drop, paste: file to data URL in 32 KiB `importFile` chunks | staged run 57 MiB of data URL (`MEDIA_IMPORT_STAGED_MAXIMUM_BYTES`) |
| guest staging | keeps the pages, then concatenates; command, mutation and snapshot each hold the string again |
| store | `ARTIFACT_STORE_OPERATION_MAXIMUM_BYTES` about 258 KiB; `ARTIFACT_ENVELOPE_DECODE_MAXIMUM_BYTES` 256 KiB per document envelope |
| picker (`pickImage`) | `RAW_MEDIA_BYTES` = guest answer ceiling, 8 MiB |

So a data URL in the document cannot carry a photo, and even today's 8 MiB is probably refused or never synced past about 190 KiB.
The design that fits: the host stores the original as a byte file (`📡️replication/🎮️mutation/🧱️byte-reference`, up to 1 GiB, written
in 4 MiB windows with progress and cancel), the document holds the reference and a preview of at most 48 KiB, and exports and
the canvas read the original from the store. Missing for that: guest read access to byte files in the export job, a way for the
canvas to read them without a hub, and the host helper. `📥️document-load-effects` imports
`🛠️ShellHelpers/🗂️byte-file-import/🟦️.ts`, which does not exist in the tree (another session's work in progress, breaks the site build).
Item 1e (preview for picked images) is not done. Refusals over the limit already show `import-size-limit` in EN and DE with the limit.

## 1b. Stored originals on the canvas (coordinator's addition): DONE for hub documents

The tests described the intended design: worker port, `documentOriginal` in the layer schema and worker backbone support existed.
Now the canvas reads the original when the screen needs more pixels than the preview, or there is no preview; at most 4 at once,
64 MP held, released when off the scene, retried on the next scene sync. Caps: 64 MiB, 16384 px side, PNG/JPEG/GIF/WebP, still images.
The worker port queues 3 opens behind the active one. Layout emits `documentOriginal` for image frames with a `blake3:` link.

Static site without a server: the port is `null` (originals are served by the hub socket only). Photos dropped there keep their
data URL, which is the original, so they are sharp; picked photos without a hub stay placeholders.

## 2. Downloads: cap 32 MiB -> 768 MiB (576 MiB of file through base64)

The cap was two constants and a matching outstanding-chunk bound; messages were already 4 KiB chunks. Changed: contract
(schema fixture, TS, both Rust constants), output slot pages 64 -> 512 (page table stays small), Blob sink gathers 4 MiB pages.

Not solved: the guest still holds the whole output until it is taken (the download is published after sealing), and Layout holds
it twice (its rope plus the chunk queue; base64 adds a third). Bounded memory needs streaming while the job runs, a change to the
retained job protocol. Native wasmtime caps a guest at 512 MiB. The host takes one 4 KiB chunk per round trip (196608 for a full cap).

## 3. `exportJson`: export job

New `LayoutExportKind::Json` writes the document with the package's JSON cursor, at most 1 KiB a turn, cancellable.
The command is owned by the export factory now; its retained-command row is gone.

## Run

- `semio-framework-segmented-download-contract`: `rust_limits_match_segmented_download_contract`.
- `semio-plugin-decl-media`: `large_original_queue_funds_one_slot_page_at_a_time`, `original_output_birth_quote_matches_neutral_slot_bounds`,
  `original_drained_output_returns_the_exact_admitted_page_table`.
- `semio-plugin` (`📤️segmented-download`): `segmented_download_constants_mirror_the_schema_owned_contract`.
- `semio-s-artifact-layout-layout-engine-export`: `exact_output_cap_accepts_max_and_rejects_one_more_byte`, `options::tests`,
  `--features testkit --test content` (`the_json_export_is_an_export_job_that_writes_the_whole_document_and_cancels`), `--test pages`.
- `...-engine-export-primitives`, `...-export-sources` (metadata, now 17 cases), `...-layout-engine` (scene unit tests),
  `...-editor-commands` (`opening_asks_for_every_document_format_and_takes_its_own_json`), `...-editor-tests` (window scope).

## TypeScript run (`repo test-file`)

Pass: `ShellHelpers/🧪️tests/🧩️component` 12 (includes a 40 MiB zip opened by fflate), `original-cap` 3, `original-port`,
`canvas-framing` 22, `scene-cache` 1, `local-select` 13, `image-startup` 1, `navigation`, media construction, `MediaTransportHost` lifecycle 12.
Worker port: 14 pass under vitest with `limits-vitest.config.mjs` (the file has no `repo` runner).
Layout `behavior.test.ts`: 45 pass, 1 fail `verifyPageDrawing` (SQLite column count, not from this lane).
