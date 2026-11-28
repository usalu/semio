# Load Model oversized file: size-limit notice

## Root cause
The wasm `request_file_open` mapped every failure to an empty list (a cancel), so the shell never told the person. The TS path notified `import-size-limit`; the wgpu shell did not.

## State found (started about 12:00)
Already in place: typed `FileOpenRefusal`/`FileOpenAnswer`, `PickedImport.refusal`, `read_picked_file` (native, refuses before allocating), `parse_file_open_answer` (wasm, page door answers `{"refusal":{notice,file}}`), page door `host-io` throws `FileOpenSizeRefusalV1` -> refusal, `begin_import_transfer` shows the localized notice (code `shell.documentTransfer.<notice>`, en+de) and starts no transfer; both wasm (`run_file_open_request`) and native (`settings-and-dock-persistence` Import completion) paths feed it. Laws: `an_oversized_file_is_a_typed_refusal_not_a_cancel` (docs-3), `a_refused_pick_is_told_to_the_person_in_both_languages` (docs-1: notice text en/de, code, severity Error, `import_transfers` empty = document unchanged), vitest "answers an oversized file as a named refusal".

## What was broken / fixed now
1. Crates did not compile (imports missing), so no law could run:
   - `shell-doc-open/🦀️.rs`: import `FileOpenAnswer`, `FileOpenRefusal`, `Locale`.
   - `import_transfer_notice` lived in `shell-session` (which depends on doc-open: cycle). Moved to `📂️doc-open/🎨️theme-file-import-and-accessibility/🦀️.rs` (next to `begin_import_transfer`), removed from the session staging file, re-exported by `shell-session/🦀️.rs` (`pub use`), so `shell-pointer` is unchanged.
   - `shell-plugins/🦀️.rs`: import `Locale`, `Terminology` (HEAD `default_app_rows` signature, commit 760, lacked them).
   - Test bins `shell-tests-docs-3` / `docs-1`: import `import_transfer_notice`, `parse_file_open_answer`, `read_picked_file`, `FileOpenRefusal`.
2. The vitest invocation ran the wrong file (`component-codec-reply`, "no tests"). `refusal-vitest.sh` now targets `📺️renderer/🧑‍🎨engine/🧪️tests/🛬️picked-files/🟦️.ts`.
3. The cargo script `cd`-ed into a directory without Cargo.toml (`did not match any packages`); `load-model-size-notice-cargo.sh` cds into `📦️packages/🦀️rust`.

## Evidence
- vitest (`refusal-vitest.sh`, output `🗑️generated/refusal-vitest.txt`): 1 file, 7 tests passed, exit 0 (includes oversized -> named refusal, within bound -> files).
- cargo: see the final status line below.
- cargo (docs-3 `oversized`, docs-1 `refused_pick`): NOT YET RUN to completion. The capacity queue held the job for over 1 h (host swapping, other agents using 4-7 GB; one earlier run compiled until the missing-import errors above, which are fixed). The job `repo capacity run --memory=3072 --cpu=2 -- load-model-size-notice-cargo.sh` is still queued; it writes `🗑️generated/lmsn-docs3.txt`, `lmsn-docs1.txt` (last line `docsN exit <rc>`) and `lmsn.done` (`exit <rc>`). A compile error in these files not yet seen by cargo is possible.
