# Rust ports of the Go-only launcher cases

`python3 -B apply.py --check` (the default, writes nothing), `--overlay DIR` for copies, `--apply` for the live tree. It applies after `../version.py` (checked on a scratch copy: `version.py`, then `apply.py`).

## Result

The 12 entries of `../README.md` step 3 hold 55 scenarios in 11 cases, plus `📌️runtime-pin-contract`.

| Class | Scenarios |
| --- | --- |
| covered by an existing test or adapter | 10 (+ the whole runtime-pin contract) |
| ported here | 29 |
| dead | 16 |

Paths below are under `🧰️framework/🛍️products/🦑️repo/🔨️modules`; `V` = `⌨️cli/🧭️repo-cli/🔖️version`, `S` = `⌨️cli/🧭️repo-cli/🏃️script-runtime`, `A` = `S/📥️adoption`. "new" tests are the files of `files/`.

| Case / scenario | Class | Test or evidence |
| --- | --- | --- |
| 🔖️version-contract | covered | `V/🦀️.rs` `native_version_matches_shared_report_vectors`, `version_flags_follow_the_global_language_prefix` |
| root: corpus resolves nearest root | port | new `V/🧪️tests/🧭️root` `every_shared_corpus_tree_…` |
| root: malformed package refused | port | same test (refusal in English and German) |
| root: final path spelling | port | `every_final_path_takes_its_ordinary_spelling` |
| root: environment chooses start | port | `every_shared_environment_chooses_its_start` |
| root: repository prefix | covered | `⌨️cli/🧭️repo-cli/🚪️entrypoint` `repository_prefix_matches_shared_os_argument_cases` |
| language: rows resolve or refuse | port | new `V/🧪️tests/🗣️language` `every_shared_row_resolves_with_its_source_…` |
| language: refusal names every way | port | same test |
| language: subtags | port | `every_shared_locale_reduces_to_its_subtag_…` |
| language: flag stops at separator | port | rows "flag after the separator…" and "last flag wins" of the same vectors |
| language: macOS system pattern | covered | `🔨️modules/⚙️runtime/🗣️language/🧪️tests/🟦️.ts` "the operating system list is read by the protocol command…". Rust reads CoreFoundation and has no pattern |
| 🗂️registry-contract | port | refusals already in `🚀️launcher/🗂️registry/🧪️tests` `live_registry_revisions_…`; new `V/🧪️tests/🗂️registry`: selection, launch environment, release record, later contract, schema digest |
| outside partition: user cache wins on Windows | covered | `V/🧪️tests` `runtime_store_priority` (Windows branch runs on Windows only) |
| outside partition: adopted once | port | `A/🧪️tests` `offline_copy_requires_…` covers one publication; the executable bit is new in `A/🧪️tests/retry.rs` |
| outside partition: race free | covered | `A/🧪️tests` `peers_publish_only_one_verified_runtime` |
| outside partition: refused adoption keeps tools copy | dead | Rust never runs from the replaceable partition: `runtime_executable` ends the start when adoption fails. The replacing rule is now tested (`S/🧪️tests/🏗️entry`, rows of `runtime-custody.json`) |
| outside partition: running image pins directory | port | `A/🧪️tests/retry.rs` (`cfg(windows)`) |
| provision: each mutation refused | port | new `S/🧪️tests/📥️provision` (Unix) |
| provision: concurrent starts download once | port | same |
| provision: tools partition wins | port | order: `runtime_store_priority`; ceiling and foreign receipt: `V/🧪️tests/🗂️registry` |
| provision: cancelled download leaves nothing | port | `S/🧪️tests/📥️provision` |
| provision: transient rename repeated | port | `A/🧪️tests/retry.rs` over `renameRetries` |
| provision: hostile sources refused | port | `S/🧪️tests/📥️provision` |
| route: agrees with shared vectors | covered | `🚪️entrypoint` `native_entrypoint_matches_neutral_vectors` (reads the `native` override rows, not the Go base rows) |
| route: planning leaves arguments alone | dead | a Go slice aliasing hazard; `plan_native_entrypoint` takes `&[String]` |
| route: script options to runtime flags | covered | `S/🧪️tests` `plans_match_launcher_vectors` |
| entry: build route | port | argv: `plans_match_launcher_vectors`; PATH, run line, run id in the child: new `S/🧪️tests/🏗️entry` |
| entry: script route | covered | `plans_match_launcher_vectors` ("cwd with equals", "watch before script") |
| entry: unknown entry and runtime | port | `an_unknown_entry_and_an_unknown_runtime_are_each_named` |
| entry: no language before download | port | `S/🧪️tests/📥️provision` `without_a_language_…` (Unix) |
| entry: child exit code | covered | `🔨️modules/🏃️process/🏗️build/📜️run-record` `a_failing_child_leaves_a_failed_record_…` (supervised child); an unrecorded Unix start `exec`s |
| entry: child environment | port | `the_child_keeps_its_environment_…` (Unix) |
| entry: `--service` refusal | port | `the_service_switch_is_refused_only_before_the_argument_fence` |
| entry: build entry version | port | `only_the_build_entry_with_its_prefix_…` |
| resident (all 14) | dead | `ForwardResident` has no caller outside its own Go test. `📚️library/🏗️build/🏡️resident/🧪️tests/🚫️retired/🟦️.ts` declares the per-worktree service and its forwarding client retired and asserts the Go entry does not call it. No Rust code reads `SEMIO_RESIDENT` |
| windows: runtime ends with launcher | port | new `S/🧪️tests/🪟️windows` (`cfg(windows)`) |
| windows: job limit layout | port | same (`cfg(windows)`, 64-bit) |
| windows: worktree has one name | port | same, any host |
| windows: only own account serves the pipe | covered | `📚️library/🏗️build/🏡️resident/🚪️client/🪟️windows/🧪️tests` `a_kernel_pipe_validates_the_server_sid_…`. The 250 ms busy refusal belonged to the retired client; the Rust client waits for its caller's deadline |
| windows: scanner hold is transient | port | `only_a_windows_scanner_hold_is_transient`, any host |
| hidden: captured helper | port | `a_child_keeps_an_existing_console_…`. Rust attaches a helper to an existing console instead of always hiding it; no window opens either way |
| hidden: shared console | port | same |
| 📌️runtime-pin-contract | covered | has `🐍️.py` and `🟦️.ts` adapters; only the Go adapter goes |

Go unit tests without a scenario, inside these cases: `Host.Say` and the `domainNeedsInstall` verb are dead (Go API; no Rust caller of that message), the Go handoff decoder is dead (the Rust seed verifies it, `📥️install/🤝️handoff/🧪️tests`).

## What `apply.py` changes besides the new files

- `V/🦀️.rs`: `choose_language` returns `LanguageChoice` or `LanguageRefusal` (kind, name, value, text); `language` wraps it. `language_subtag` honours `neutralTags`. `distribution` is extracted. Three test modules.
- language schema: definitions `LanguageChoice`, `LanguageRefusal`.
- `S/🦀️.rs`: `Refusal {id, fields, code}` (new schema `S/🧬️schema/🚫️refusal.json`) returned by the new `route_runtime` and by `acquire_runtime`. Three test modules.
- `A/🦀️.rs`: `rename_retrying` and `rename_transient` extracted. **Behaviour fix:** `download_lease` verifies again after it takes the lock, else a peer publishing between check and lock made a second download.
- `A/🎒️fleet-archive`: **behaviour change:** an archive without its member now says `extractFailed` (the registry message existed, Rust said `downloadFailed`).
- `🪟️windows-child`: `console_flags`, `job_limit_layout`.
- `🚀️launcher/📦️workspaces`: `windows_spelling` compiles on every host.

All refusal texts stay the registry's and the protocol's English and German; none is new.

## Not verified

- Nothing was compiled or tested. rustfmt parses every new and edited Rust file; `apply.py --check` passes on the tree of 2026-12-22. `S/🦀️.rs` is being edited by others, so a replacement can stop matching.
- The new Python oracles were not run.
- Windows code and tests were never built. Likely risks: dead-code warnings for `job_limit_layout` in crates that include `windows-child` by path; the parent-death helper's `--exact` name.
- The loopback tests need `curl` (or the Python fallback) and assume curl's exit code 63 for the oversized body.
- `extractTooLarge` is still never emitted by Rust (an oversized member says `extractFailed`).

## For the deletion wave

- Feature files that keep only Python adapters or none need their entries in `🚀️launcher/🔮️oracles/🔣️.json` and `🚀️launcher/README.md` settled; `🛰️resident-contract`, `🪟️windows-contract` and `🫥️hidden-children` have only Go (delete the folders, keep the windows and hidden fixtures, which the new tests read, and `📥️provision-contract`, `🧭️root-contract`, `🏗️entry-contract` fixtures).
- Readers of Go sources to change: `🚫️retired/🟦️.ts` (reads the Go entry), `🔍️discovery/🐹️go-layout/🧪️tests`, `⚖️laws/🚷️raw-process-spawn`, `⚙️runtime/🗣️language/🧪️tests/🟦️.ts`, `⌨️cli/📦️packages/🐹️go/go.mod`, `go.work`, `dependabot`.
- `🚀️launcher/🗂️registry/🧪️tests/handoff.json` loses its only reader (Go).

## Found on the way, not touched

- `📚️library/🏗️build/🏡️resident/🚪️client/📨️frames/🦀️.rs` and `🔑️key/🦀️.rs` are wired into no module, so they and their tests are never compiled.
- Not examined (outside the 12): `🏠️machine-state`, `📜️run-record`, `🕳️empty-workspace`, `🛰️fleet-provision`, `📦️workspace-links`, `🏷️managed-workspaces`, `📥️install-contract` and the other folders of `🚀️launcher/🧪️tests`.
