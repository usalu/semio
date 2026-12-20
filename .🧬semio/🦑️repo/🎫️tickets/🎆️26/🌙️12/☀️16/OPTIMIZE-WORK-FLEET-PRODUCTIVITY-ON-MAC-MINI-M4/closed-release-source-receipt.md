# Closed release source receipt refusal on g1-m06 (2026-12-20)

## What the receipt is
`release-source.json` (schema `🔌️mcp/🔨️build/📦️release/🔣️.json`, closed object, at most 8192 bytes) is written by `stageFrozenRepoReleaseV1` next to the built `repo` in `.🧬semio/🦑️repo/⚡️cache/🗃️bin/release/repo/` and copied by the native installer (`📥️installation/🧬️generation/🦀️.rs`, `Store::stage`) into every installed generation `~/.local/share/semio/repo/g/<id>/release-source.json`. The generation's pair receipt records the receipt digest. "Closed" means the schema validator accepts it (no extra, no missing key).

## Root cause
The refusal is thrown by `release_evidence` for the retained receipt of the generation the activation pointer names, not for the receipt of the new build (the TypeScript side verifies that one first and would say "Verified native release receipt required"). `Store::publish` called `discard_unreadable()?` and `selected()?`, which both read the active generation through `active()`/`pair()`; a torn, replaced or older-format retained receipt there is `InvalidData`, so every install on that host refused before it could stage the new generation, forever (the new generation was never reached, so it could never replace the broken one). `activate` and the old-format dispatch tests already treated such a record as replaceable (`selected_or_replaceable`); `publish` did not. m06's day of stale replica files, rebaselines and restarts explains how its installed generation got a bad receipt; the file itself lives under `~/.local/share` on m06 and cannot be read from here.

## Fix
- `Store::publish`: an unreadable active generation (absent or `InvalidData`) skips the cleanup (it keeps the strict refusal and deletes nothing, as the `cleanup-safety` vectors require) and counts as no prior, so the new generation is staged and activated; the damaged generation is cleaned by a later install once nothing names it. A held or running generation is never deleted (unchanged).
- `release_evidence` now names the file and its state in EN/DE: missing (kind `NotFound`), too large, torn (length changed), digest differs from the recorded one, not UTF-8, not closed by the schema (with the validator's reason).
- Help noise: the two `--help` probes of `InstallScript` (`source --help`, `repo --help`) ran with inherited stdout, so every install log carried the whole `repo` help; they now run with `stdout: ignore` (stderr and failures still show). The stage command itself (`bash 🐚️.sh setup`, `REPO_BOOTSTRAP_INSTALL_ONLY=1`) is correct.
- Adopting the published green generation is unchanged: it happens before the build; the failure was in the publish step after adoption/build.

## Tests
- Language-agnostic vectors `🧬️generation/🧪️tests/receipt-state.json` (+ closed schema `receipt-state.schema.json`): 7 states and 3 recoveries.
- Rust (`semio-framework-repo-installation`): 44 pass, including `a_receipt_refusal_names_the_file_and_its_state_in_both_languages` and `a_damaged_receipt_of_the_active_generation_is_replaced_by_the_next_publication`.
- TS: `receipt-state.test.ts` (Ajv as independent oracle of "closed" for every mutation), plus installation tests; 16 pass, 0 fail (the source-shape assertion of the installer test was updated for the quiet probes).
