# Opaque "Run ended with exit code N" Readiness Blockers

## Finding
- 67 open fleet-readiness blockers (65 `exit code 1`, one `124`, one accepted `g1-m03-1`) were summarized by the run ending alone, e.g. "Run 2026…-w7rnwp ended with exit code 1: output and log in <path>". Nearly all came from g1-m10.
- They were filed before the reporter had cause-line selection. Their stored detail (the last 20 log lines) did hold the real cause; the current policy already finds it there. The evidence logs `ready-log-<stage>-failed.txt` are overwritten by each retry, so the stored detail is the only record of the old runs.
- Real causes behind the 67: `@iarna/toml` dangling dependency store (47), "Original underlying placeholder directory required" (16), "Case-sensitive host filesystem required for a directory partition" (2), "Immutable Store input named identity changed" (1), supervisor stall refusal "This process (repository:build) made no progress" (1).

## Log survey (all `ready-log-*-failed.txt` of the store)
36 logs end in a declared cause line. The rest carried a cause the policy did not know, and the fallback "last non-noise line" often picked junk (`Bun v1.4.2 (macOS arm64)`, a drive-letter disk fact, `Partition / has N GiB free; the command starts.`, `graph: heap census`, `Waiting for the repo graph service`, rustup `info:` lines, the `Run <id>: output and log are kept` note). `First failure (bun test): …` and `First failure (rustc) in <crate>: …` did not match `First failure: ` at all.

## Schema (`📣️blocker-report/🧬️schema/🔣️.json`, `ReportPolicy`)
- `causePatterns`: added `Cause:`/`Ursache:`, `First failure (<tool>):`, the stall refusal, the wrapper no-signal sentence, host warden end, worker-status service failure, "published … partition is missing", "Cache partition … has a mount", "partition … is not attached", "tool … was not set up", `Import refused:`, runtime registry handoff refusal, the German build-tool refusal, "Exact qualified dependency graph status required".
- `noisePatterns`: added the run note, drive-letter disk facts, rustup/`warning:` rows, `Bun v…`, partition-fits notes, heap census, `Waiting for …`.
- `summaryRules`: the prefix rule now strips `Cause`/`Ursache` and `First failure (<tool>)`; `min` is a size/duration unit (`<n>`).
- New: `maximumCauseCharacters`, `texts.causeLog`, `texts.causeNone` (en and de).

## Emitting side
`readyBlockerCauseLineV1(lines, ending)` (reporter module, twin in the Python oracle): when no line of a failed stage carries a declared cause, it appends `Cause: <last non-noise line>`, or, for a log of only noise, the bilingual `Cause: the stage ended (<ending>) and its log holds no cause line / Ursache: …`. The readiness supervisor (`🚦️ready/🟦️.ts`, failure path) appends it to the lines mirrored into `ready-log-<stage>-failed.txt` and to the lines handed to the blocker port, so every failed log now ends with a cause and the stage-independent summary is stable.

## Tests
- `🧪️vectors.json`: six new `causes` (real log excerpts of the families above) and a new `causeLines` section (5 rows); `🐍️.py` computes both independently.
- `🧪️tests/🟦️.test.ts`: 9/9 pass (`SEMIO_PYTHON=.venv/bin/python bun test`), two new tests (cause lines against vectors and Python, cause-less logs of two stages give one summary). Supervisor module still loads; `🛑️external-stop` and `🧷️failure-log` tests pass (12/12).
- Not run: `repo typecheck`/Rust; the supervisor edit is two lines in the failure path.

## Triage (`rederive-opaque-exit-reports.py`, dry run by default, `--apply` files and triages)
It re-derives the cause from each stored detail, groups by normalized cause, finds the existing blocker or files one proper report (which dedupes by fingerprint), and triages the opaque ones as `duplicate`. Applied result, a re-run finds 0 opaque reports:

| Reports | Cause | Target |
| --- | --- | --- |
| 47 | `@iarna/toml` cannot be resolved (storage image not attached) | g1-server-828 (new, open, 85 occurrences; old chain root g1-m20-7 was already resolved) |
| 16 | Original underlying placeholder directory required | g1-server-876 (new) |
| 2 | Case-sensitive host filesystem required for a directory partition | g1-m16-86 (existing) |
| 1 | Immutable Store input named identity changed | g1-server-895 (new) |
| 1 | supervisor stall refusal, no progress | g1-m18-85 (existing, accepted) |

The generated plan file was deleted.
