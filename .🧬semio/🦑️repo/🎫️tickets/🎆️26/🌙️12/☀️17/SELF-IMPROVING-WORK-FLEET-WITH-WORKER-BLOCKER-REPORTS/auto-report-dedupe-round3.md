# Auto-Report Dedupe, Round 3

## Problems seen in `repo blocker list`

1. The same cause from different stages or logs stayed apart (g1-m20-7, g1-m20-6, g1-m10-127, g1-m10-129: the same "@iarna/toml cannot be resolved").
2. Messages that differ only by numbers stayed apart (g1-m12-386 "11087 MiB free" vs g1-m12-295 "11050 MiB").
3. `SEMIO_LANGUAGE=en repo blocker list` printed the English and the German header line.

## Root causes and fixes

### 1. Fingerprint depended on the stage

`fingerprint = sha256(category, normalized area, normalized summary)` and the reporter's area was `fleet readiness <stage>`, so `native` and `dependencies` never met. Fix in the reporter schema (`ReportPolicy`):

- `areaPrefix` is now `area` = `fleet readiness`, with no stage. The stage moves to the first detail line (`Stage native / Stufe native`, text `texts.stage`), so a confirmation note still says where it happened; the suggestion keeps naming the stage and its log.
- The path rule has a lookbehind `(?<![\w@.])`: a scoped package `@iarna/toml` keeps its name instead of `@iarna<path>`.

### 2. Numbers and the German half

Looking at the live summaries showed two causes for the MiB variants:

- Sizes differ: new rule `\b\d+(?:\.\d+)?(?=\s*(?:[KMGT]i?B|bytes?|ms|seconds?|minutes?|hours?)\b|%)` gives `<n>`. Ids, exit codes and stage numbers (no unit) stay.
- The German half was joined with ` | ` (not ` / `), so the 200 character cut landed at a different place for 11087 and 11050 and split the blockers. The bilingual rule is now ` [/|] .*$`.

Vectors (`🧪️vectors.json`) gained five rows (scoped package, two MiB variants, the pipe variant, durations/fractions/percent). The independent Python model (`🐍️.py`) reads the same schema, so parity holds; `🧪️tests/🟦️.test.ts` gained a test that folds the same cause from two stages and two origins, and two MiB sizes, into 2 blockers with `area` `fleet readiness`.

### 3. One language per table

- Schema first: `🚧️blockers/🧬️schema/🔣️.json` `$defs.Table.const` declares the column labels and the empty answer for `en` and `de`.
- `table(rows, language)` lives in the domain wire module in both implementations (Rust `🪞️wire/🦀️.rs`, TS `🪞️wire/🟦️.ts`), prints a single header line, and answers `None`/`undefined` for a language without text (no fallback language).
- Rust CLI (`⌨️cli/…/🚧️blocker-verbs/🦀️.rs`): resolves the language with `domain_language` (`--language`, `SEMIO_LANGUAGE`, locale, OS list, else the refusal of the language protocol) before the verb works; `--json` needs none.
- TS twin command (`⌨️command/🟦️.ts`): same through `chooseLanguageV1`; `--language` is now an accepted flag.
- Oracle: `🔮️oracles/🐍️.py` `table()` renders independently; `🔬️expected.json` regenerated with `tables`. `🔣️.json` of the oracles declares the capability `repo.blockers.table-language`.
- New case `🧪️tests/🗣️table-language/` (feature, Rust, TS, Python oracle) over `tables` in `📥️scenarios.json`: en, de, empty answers and the unknown languages `fr` and the empty string.
- Unit tests: Rust `tables_speak_one_language_and_match_the_oracle`; bun test "the human table speaks one language" (flag wins over the variable, refusal for an unoffered language, `--json` needs none, native parity when `SEMIO_BLOCKERS_NATIVE_REPO` is set).

Test hygiene fix found on the way: under `bun test` the repo's preload makes `tmpdir()` live inside the worktree, so `runBlockerCommand` without `root` found the live `.🧬semio` and wrote `xtest.jsonl` into the live blocker log. The twin calls in `🔬️unit/🟦️.test.ts` now pass `root`; the stray `xtest.jsonl` files were deleted.

Not changed: the one-line bilingual confirmations and refusals of `report` ("reported blocker X / Blocker X gemeldet", missing flag texts) still print both languages; the request named the table header.

## Folding the live log

`fold-readiness-duplicates-round3.py` (dry run by default, `--apply` triages): re-normalizes each open readiness blocker's stored summary with the current policy, groups by category plus normalized tokens, keeps an accepted/deferred blocker or else the earliest as target and triages the other open ones `duplicate` with a note. It never touches resolved, rejected or accepted blockers as sources and never resolves anything. Summaries that are only a run ending or a bare exit code ("Run ended with exit code 1 …", 65 reports behind accepted g1-m03-1) are not folded: their real cause is unknown.

See the result section at the end of this file.

## Result

- Live log before: 512 listed (open, accepted, deferred) blockers; the script folded 374 as duplicates (350 into the "rust cache image needs <n> MiB" blocker, then 5, 3, 3, 2, 2, 2, 2 and singles); now about 150 are listed and a dry run folds 0.
- g1-m12-386 is the canonical blocker of the size family (g1-m12-295 -> g1-m12-44 -> g1-m12-386, 751 occurrences). The triage of g1-m12-386 itself failed with a cycle refusal because g1-m12-44 had meanwhile become its duplicate (a concurrent report/triage), which is the intended end state.
- The iarna family: g1-m20-6, g1-m10-129 and g1-m10-127 fold into one chain whose root g1-m20-7 was resolved by someone else while the script ran; three further triages reported "already resolved" (g1-m20-7, g1-m07-98, g1-m12-91) and were left alone. Nothing was resolved by this ticket.
- Old reports keep the summary `@iarna<path> ...` while new ones read `@iarna/toml ...`, so the next report of that fault creates one new blocker and then folds by itself.
- Verification: reporter `bun test` 7/7 (vectors + Python model), blockers unit `bun test` 9 pass 5 skip (native-only) 0 fail, oracle verify exit 0, case `🗣️table-language/🥒️.feature` passes (Rust, TypeScript against the Python oracle). `🗑️generated/` holds only the apply log.
- Not compiled: the Rust CLI wiring (`🚦️verbs/🚧️blocker-verbs/🦀️.rs`, the `blocker` language control in `🚀️run-and-projection/🦀️.rs`). `repo cargo check` stayed in the capacity queue ("Waiting for host recovery") and was cancelled; the domain crate (`🪞️wire/🦀️.rs`) is compiled and tested by the case. Run `repo cargo ... check -p semio-framework-repo-cli-verbs` and the cli crate once the host has memory, and reinstall `repo` so the installed binary prints one language (the installed one still prints both).

## Round 4: APFS host commitment summaries carried JSON

### Problem

The stage cause of `HostCommitmentRoomError` is `APFS host commitment would exceed free space above its reserve: {"version":1,"reason":"held-commitments","availableBytes":…,"floorBytes":…,"heldBytes":…,"requestedBytes":…,"shortfallBytes":"…"}`. The numbers vary per run, and the summary (200 characters) kept the JSON, so every run was its own blocker. The live log held 92 open blockers of that one fault family with two reasons (`held-commitments` 88, `insufficient-free-after-floor` 4).

### Fix (reporter, `📣️blocker-report`)

- Schema `🧬️schema/🔣️.json` `ReportPolicy.summaryRules`: two rules after the `<n>` size rule. The first replaces `: {"version":N,"reason":"` with ` (` when the reason follows; the second replaces the rest of the object (`","key":…}`, or up to the end of a stored summary cut inside it) with `)`. The result keeps the reason: `APFS host commitment would exceed free space above its reserve (held-commitments)`. No capture groups, so the same declared rules work in the TypeScript (`gu`) and the Python (`re`) twins without a replacement dialect.
- `🧪️vectors.json`: four `summaries` rows (held-commitments with two sets of numbers, insufficient-free-after-floor, and a stored 200-character summary cut inside the JSON). `🐍️.py` reads the same schema, so it is the independent check of the rules.
- `🧪️tests/🟦️.test.ts`: "an inline JSON tail is folded to its reason, so the numbers of one commitment fault make one blocker per reason" (three reports, two reasons, two blockers with the reason-named summaries).

Verification: `~/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun test` on the reporter test file: 11 pass, 0 fail (vectors and Python model equal, including the fingerprints).

### Folding the live log

`fold-apfs-commitment-round4.py` (this folder; dry run by default, `--apply` triages). It takes the open blockers whose stored summary starts with the APFS prefix, re-normalizes them with the current policy, groups by the normalized summary (one group per reason), and triages every other open member `duplicate` of the earliest open member of its group.

- Dry run before: 92 open blockers in 2 groups: 88 held-commitments (87 folded into `g1-m11-120`, the earliest) and 4 insufficient-free-after-floor (3 folded into `g1-m11-181`).
- Applied: 90 folded, no triage failures. Re-run dry: 0 folds.
- Result: `g1-m11-120` (held-commitments) and `g1-m11-181` (insufficient-free-after-floor) stay open. Their stored summaries still show the old JSON text because the stored summary is not rewritten; the new reports fingerprint to the same two blockers.
- Not changed: other open blockers (the round-3 groups), resolved and accepted blockers, and the stored summaries.
