# First look at the new `repo` (2026-12-23, 12:53 to 13:00)

Installed launcher 1.1.0, live tree, 23 commands with `--language=en` and `--language=de` each, read-only, 60 s limit per command.
`-` in the exit column means: stopped by me after 60 s without an answer.

## In order: one language, right exit status

`--version`, `leases status`, `capacity status`, `session list`, `claim list`, `scheduler status`, `tools list`, `cache status`, `fleet status`, `doctor --only=capacity`, `limits` and `land status` end with 0 in under a second.
`frobnicate`, `run` without a task and `cache stauts` end with 2 and say what is known. `run-record show nope` ends with 1 and says so.
Exceptions in wording are listed below.

## Wrong exit status or behaviour

| command | now | should be |
| --- | --- | --- |
| `leases` | JavaScript stack trace with "Expected repo leases status", exit 1, both languages | 2 with "needs a subcommand" as `run` does |
| `capacity status --bogus` | unknown option is ignored; one call answered with 0 after 37 s, the other not within 60 s | 2 at once, naming the option |
| `show project nosuch` | exit 1, "holds no sealed generation", does not name the project | unavailable (69) when no generation is there; 2 or 1 with the project's name when it is. `show projects` answers from the declarations, so this one could too |
| `run nosuch:build` | no answer in 60 s, waits for the snapshot and for memory first | refuse before any waiting |
| `test-file does/not/exist.ts` | no answer in 60 s, same reason | 2 at once: a missing file needs no memory |

## Mixed languages

| where | sentence |
| --- | --- |
| every command that runs work (`run`, `test-file`, `show`, `service host`) | "Run … : output and log are kept on this machine in … / Lauf … : Ausgabe und Protokoll liegen …", at the start and again at the end, although `--language` is given |
| `service host status` | every sentence twice, once per language |
| any waiting command, `de` | "[capacity] admitted command: 1 job(s) …", "work has to run, waiting 10s to grow the reservation …", "reservation grown from …": English only |
| before a snapshot | "[implementation] Promoting the live tree to a sealed snapshot …": both languages in every case |
| `doctor --only=capacity`, `de` | "(tool-query, memory)" untranslated |
| `capacity status`, `de` | guard states `cooling`, `enforce` and the kill journal's reasons ("owned termination of a verified process") untranslated |
| `tools list`, `de` | states `missing`, `path`, `runtime`, `package-script` untranslated |

## Unclear

| sentence | why | proposal |
| --- | --- | --- |
| "-1291 MB spare above the 3276 MB floor" / "-1291 MB frei" | negative free memory | "1291 MB short" / "es fehlen 1291 MB" |
| "semio steps aside: a project is not registered; the TypeScript route takes over" | inner workings, nothing to do for the reader | only with a verbose option |
| "up to 72998 s old", "ended 1111s ago", "vor 10937 s" | long times in seconds, with and without a space | "20 h", "18 min", "3 h" |
| "graph: absent, ? of 6.00 GiB", "peak ? MB", "owners re-inferred ?" | a question mark for "not measured" | leave the value out, or "unknown" / "unbekannt" |
| "1 job(s)", "7 alert(s)", "9 Lauf/Läufen", "2 Alarm(e)" | written for both numbers at once | one form for one, one for many |
| "5.3 h", "1.62 GiB" in German | decimal point | "5,3 h", "1,62 GiB" |
| "holds no sealed generation", "Vertrag 1", "(default)", "[image 7]" | terms of the implementation | say what to do: "the project list is not built yet" |
| kill journal in `capacity status` | lines of several hundred characters | the newest three, one line each |

## Seen in passing

The disk clean-up of this Mac had failed 68 times in a row at that time (exit 75, "freed 0 B") with 14.7 to 16.9 GiB free. Nothing was changed.

## What became of it (`first-look.patch`)

State: 2026-12-23, 17:10. Nothing of this is live yet.

Rust tests, run in a copy of the tree without `.git`:

| Crates | Result |
|---|---|
| `repo-cli-fleet-command` | 18 of 18 pass |
| `repo-command-build` | 6 of 6 pass |
| `repo-fleet-status-readers` | 35 pass, 3 skipped |
| `repo-doctor` | 10 of 10 pass (the last one rerun alone after its expected text was entered) |
| `repo-cli` | 327 library tests pass (one of them rerun alone after a fix), 4 fail, 7 skipped; its other tests pass |
| the other crates of the patch that were tested | pass |

The four failures in `repo-cli`, and the one that is fixed:

- `native_build_syntax_matches_shared_public_vectors`: ours. `repo build session` was not refused. Fixed in `📖️help/🦀️.rs`; the test passes.
- `the_native_producer_gives_cargo_owners_the_definitions_typescript_infers`: known, see `native-execution/round-18-results.md`.
- `sealing_again_leads_out_of_a_stale_report` and `a_native_fresh_seal_leaves_the_shared_head_byte_for_byte`: probably because the copy has no git; not checked in the real tree.
- `the_server_answers_the_recorded_handshake`: the recorded example is outdated since the page size changed from 64 to 256; native-run corrects it.

TypeScript: 11 test files around the graph generations, the doctor's storage part and the tool retention fail; the same tests fail with the live files.

| finding | now |
| --- | --- |
| `leases` alone | refused by the front door with 2: names the subcommands and the help. The same holds for every command that only works with a subcommand |
| `capacity status --bogus` | refused with 2 at once, naming the option. The same holds for every subcommand that only reads |
| `test-file does/not/exist.ts` | refused with 2 at once, naming the path |
| `show project nosuch`, `run nosuch:build` | not in this patch: done by native-run (`ports/native-execution`) |
| both languages in one output | the entry point sets the language from `--language` before anything is printed; run lines, capacity lines, snapshot lines, `service host` and the failure texts follow it. Without a choice both languages are printed |
| untranslated words in `doctor`, `capacity status`, `tools list` | every closed value has authored words in English and German; an unknown value stays as it is |
| negative free memory | "1291 MB short of the 3276 MB floor" / "es fehlen 1291 MB zur Untergrenze von 3276 MB" |
| long times, plural forms, decimal comma | one shared helper for Rust and TypeScript: `🗣️language/🔢️quantity` |
| "?" for "not measured" | "unknown" / "unbekannt", or the part is left out. `--json` keeps its field names, codes and `null` |
| "holds no sealed generation" | "the project list of this checkout has not been built yet", with the command that builds it |
| "(default)", "[image 7]" | "built-in value", "[image lock]" / "[Sperre image]" |
| "Vertrag 1" in `--version` | unchanged on purpose: the checks that recognise the installed launcher read this text |
| "semio steps aside" | native-run prints it only while profiling is on, in its next round, with `semio_framework_repo_profile::enabled()` from this patch |
| "interventions s/r/c 2/0/1" | "runs: 2 paused, 1 stopped" / "Läufe: 2 angehalten, 1 abgebrochen"; a 0 is left out |
| "Image" in German for a source snapshot | "Schnappschuss"; "Image" now only means a disk image |
| kill journal | the newest three, one line each; `--json` shows all |

Text inside `--json` that was already written for people follows the new wording, for example "2 h" instead of "2.0 h".
Deleted: three leftover tests (`zz-dbg.test.ts`, `zz-de.test.ts`, `🟦️-orig06.ts` beside `current-never-builds`).
Not done: progress lines of `broken sweep` and `schedule`, `fleet why-not-ready`, and the disk clean-up line in the warden log still use "time(s)", raw seconds or "?".
The capacity growth client (`🎫️gate/🌱️growth-client`) has no message table; its sentences stay in the Rust source, in both languages.
