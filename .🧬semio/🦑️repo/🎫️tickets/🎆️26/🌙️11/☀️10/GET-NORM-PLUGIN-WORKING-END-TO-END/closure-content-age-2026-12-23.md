# Age limit for `.cache/f/closure-content` (23 December)

Patch: `closure-content-age.patch` (12 files), undo with `closure-content-age.reverse.patch`. Not applied. `git apply --check` passes on the live tree.

## No reader needs an old record

| Point | Evidence (text search of `🧰️framework`, TypeScript, MJS, Rust, Python) |
|---|---|
| One reader | `closureContentHoldsV1` in `🧭️script-inputs/🟨️.mjs`. No other code names the folder, except its test. |
| One way in | `closureGraphFactHoldsV1`, tried only after the stored graph could not confirm the row; registered as the `closure-graph` judge of observation rows. |
| A missing record is a normal state | It returns `false`: the row does not hold and the work runs again. No wrong answer can follow. The writer already skips records (read-only store, no machine folder, unreadable file, swallowed error). |
| One caller turns `false` into an error | `🕸️dependencies/🟦️typescript/⚙️configured/🟦️.ts` ("Configured Source resolution changed"): it rechecks rows of its own run, whose records are minutes old. The search for throwing callers was textual and covers direct calls only. |
| Local only | The folder lies in `.cache` of the workspace; nothing found that copies or publishes it. |

The cost of removing a record is therefore a rerun, never a wrong result.

## Rule

A record leaves 3 days after it was last **written or used** (`closureContentAgeMilliseconds`; coordinator's decision, disk is the bottleneck). Writing the same closure again and a successful judgement refresh its time; before, the time was the creation time.

`repo cache gc` collects the records in its graph step, **before** it asks for the graph image. This matters here: without an image (`repo cache status`: graph absent) the step returned "graph absent" at once, so a collection inside it, as in my first draft, would never have run. The line is reported in English and German, followed by the absent-image line. The collection takes no lease; a concurrent reader of a removed record sees it as missing.

## Figures at 04:25

| Limit (by creation time) | Files | Size |
|---|---|---|
| all | 1819 | 2.56 GB |
| older than 1 day | 1557 | 2.17 GB |
| older than 3 days | 779 | 0.99 GB |
| older than 7 days | 365 | 0.44 GB |

The oldest is 7.8 days. At 3 days the first collection frees about 1 GB; it judges by creation time, because no use was recorded yet.

## Tests

13 pass, 0 fail in a scratch copy: 3 shared vectors with a Python model, dry run and real run on files; a judgement and a rewrite refresh the time, a removed record makes the row not hold, answering again restores it; without a graph image the records are collected and reported, nothing else is opened.

Type check (live files with the patched content laid over them): the reclaim, retention and content-key files and their tests are clean, as on live; the new `content` port of the cache gc command is clean in a probe of its own. The command file as a whole was **not** checked: it needs more than 5.5 GB, the memory warden stopped both tries. Not tested: the `repo cache gc` command itself (never run here). Not verified: how often it runs on this machine.
