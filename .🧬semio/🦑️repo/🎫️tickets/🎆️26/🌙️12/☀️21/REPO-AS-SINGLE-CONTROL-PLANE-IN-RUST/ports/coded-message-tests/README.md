# 🗣️ Coded messages: the way to the person

A refusal built with `refuseBuildV1` keeps a machine line in `error.message` (`failed build.x {…}`). Only `renderRepoErrorV1` and its helpers turn it into a sentence. This note follows every way such an error can take from the graph service and the build runner to a person. Everything was judged by reading, except the three tests at the end.

## Answer

No, not every one was rendered. Six ways showed the machine line. Patches 1, 4, 5, 6 and 7 close them.

| Way | Before | Now |
|---|---|---|
| Service → socket → client (`internal`, `internal-repeated`, project failed, source failed, registry changed) | `failureMessageV1` put `error.message` into both languages. The client prints what it receives. | The service renders each language and puts it into that language's sentence (patch 1). |
| Slice worker → service | Code, key and values cross, but the service may not know the catalog. The person then saw the key. | The worker also sends its rendered sentences (patch 1). |
| Refused start of the service → exit log → client | Rendered in both languages already. | Unchanged. |
| Crash of the service → exit log → "the service exited: …" | First line of the stack, which is the machine line. | Both languages, then the frames (patch 4). |
| Shared log of a scheduled run (other callers see its tail) | Stack with the machine line. | Both languages, then the frames (patch 4). |
| Last line of a failed planned run (also in the run record's output) | `RepoError: failed build.…` | The sentence in the caller's language (patch 5). |
| `repo service host start` that fails | Machine line inside the sentence. | The caller's language (patch 6). |
| Entry script around the sealed start; reason of a failed reload in the host status | Machine line. | Rendered; the reload reason in both languages, because the row has no language (patch 6). |
| A project whose graph cannot be read (alone, several, withheld, retry, farm child, registry repair) | Machine line in both languages. The German "withheld" line also contained the English cause. | Each language has its own cause (patch 7). |
| TypeScript commands through `reportBoundaryErrorV1` / `reportRepoErrorV1`, sealed trampoline, resident executor | Rendered already. | Unchanged. |

The service log and the `message:` line of a failure block keep the machine line. In the failure block, both rendered sentences stand directly above it.

## Patches

Each applies alone on live; all seven apply in order and in reverse order with the same result. No Rust.

| Patch | Files | Cause |
|---|---|---|
| `1-service-words` | 9 | The service sends the machine line as the message. A message field may now be `{en,de}`. |
| `2-killed-worker` | 4 | English ` (killed by …)` was a value inside the German sentence. Now its own message, `resident.slice-worker-killed`. Corrects `✂️cut-stops` and `🔁️restart`. |
| `3-daemon-socket-test` | 1 | Outdated test only. `daemonEndpointsV1` has no caller outside its tests today. |
| `4-log-and-exit-record` | 4 | Logs a person reads were written from `error.stack`. New helper `errorStackV1`. |
| `5-run-last-line` | 2 | `runFailureTextV1` used `error.message`. |
| `6-start-and-door` | 4 | Host start, entry script and reload used `error.message`. |
| `7-owner-failure-words` | 3 | The project failure text used `error.message`. `reason` stays as it was, because the registry follow classifies by it. |

`1` and `named-outcomes/1-named-grant-outcomes`, `2` and the same patch, `2` and `service-reds-3/regrow-books-need`: both orders apply.

## Patches 8 to 10 (written later, nothing run)

Apply after 1 to 7, in this order. 9 needs the key from 2.

| Patch | Files | Content |
|---|---|---|
| `8-words-in-values` | 27 | A value inside a message may be `{en,de}` in the shared catalog too (type, reader, both schemas, corpus, Python oracle). The resident has no English phrase inside a German sentence left that the law or a reading found: slice pool, exit log, lost service, launchd, protocol refusals. 31 new texts `words-…` in the resident schema. |
| `8b-growth-line` | 1 | Two more phrases on one line of the slice pool. If `service-reds-3/lapsed-growth-counts` is live by then, take `8b-growth-line.after-lapsed-growth.patch` instead. |
| `9-transient-by-key` | 6 | `sidecar/ready` recognises our own messages by key. |
| `10-text-argument-law` | 6 new | The law, its ledger and an independent Python checker. |

**9, the pattern in `sidecar/ready`.** The schema lists message keys in `sourceTransientMessages`. `messagePatternV1(key)` builds the pattern from the catalog, in both languages, so a changed wording changes the pattern with it. The test lines come from the code that prints them. A second pattern was blind as well: `process.source.…` looked for the machine line, but these errors are printed as sentences. Its 24 messages of the classes refused, invalid and missing are now listed by key.

**10, the law.** What fills a placeholder is a name, a number, another message or `{en,de}`. A literal with a word next to a space is a phrase. The ledger holds the 51 phrases left in 30 files outside the resident; it may only shrink. It judges TypeScript and JavaScript in the repo modules, the process module and the file system module. It does not see a phrase that reaches the message through a variable, and it does not read Rust. If other patches change one of the 30 files first, cut the ledger again with `🐍️.py cut <workspace>`.

`💾️storage/🧹️cleanup/🎛️command` compares a message value with the phrase "no funded child". Whoever clears that ledger row must change both places.

## Checked

- Run, one at a time, in the copy with workspace links inside the copy: `✂️cut-stops` 10/0, `🔁️restart` 11/0, `🏠️machine-daemon` 11/0 (13.8 GiB free).
- After that run, two handover lines were taken out of patch 1 so that it fits `named-outcomes`. None of the three tests loads that file.
- Parsed: all 23 changed code files. Relative `from` imports resolve. Outcome law unchanged at 66 findings.
- **Not run:** the new or changed cases in `🧯️failure`, `🗣️restart-cause`, `🏷️worker-error`, `🚨️error`, `🏃️run`, `🚀️start`, `🛟️owner-isolation`, and the neighbours `🌐️host`, `🔁️same-cause`, `🏷️owner-named`, `🥞️failure-frames`, `🔄️reload`, `🚦️startup`, `🧭️registry-follow`. They wait for TESTS OK. No type check.

## Checked for 8 to 10

- By script: every edit hits its place exactly once; the patches apply in order, also with `named-outcomes`, `lapsed-growth-counts`, `cancelled-slice-peak-is-a-bound`, `regrow-at-the-last-cut`, `start-rows`, `second-look` and `alone-restart` before or after them where those still apply to live. Relative imports resolve, JSON parses, every new text exists in both languages and is used. The counts of the older language law do not change.
- The Python checker finds the expected lines in all 20 cases of the corpus. The TypeScript side of the law has **not** run.
- **Not run:** all tests, a syntax check of the new TypeScript, the type check. Wider value types can surface in the type check.
- To run for 8: `🗣️language/{📖️catalog,🚨️error,📣️progress}`, resident `🧾️exit-log`, `🔁️lost-start`, `🪦️service-end`, `🍎️launchd`, `🛡️consent-service`, `🏃️slice-run-alone`, `📈️grant-growth`, `🗣️restart-cause`, `🫥️quiet-service`, `🌐️host`, `🏛️service`, `🧯️failure`. For 9: `🧱️source-transient`, `🛑️external-stop`. For 10: `🧩️text-arguments`, `🗣️corpus`.
