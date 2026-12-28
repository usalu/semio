# 🤐️ Fleet hosts: name a machine that publishes nothing

Stage `~/.local/share/semio/silent-machine-stage` (not landed). No base on `b7-source-stage`: it holds no path of `🖥️hosts`.

`repo fleet status --section=hosts` is answered by TypeScript: the native status route leaves that section to it (doc of `⌨️command/📊️status/🦀️.rs`). Read from the source, not run. Plain `repo fleet status` is native and does not show these findings.

## What it does
- New finding `publishes-nothing`: attestation at most 120 s old, ground `ok`, `sync: false`, not retired (`retired.json` `retired: true`), newest own journal entry at least 12 h old. Hub: alert; else warning.
- `receive-only` says `no own publication since <UTC>`, or that the last publication is unknown.
- The text says the machine attests no reason and that `repo fleet mesh call <origin> status` shows the cause in field `rebaseline`. It claims no marker.
- **Time source:** the `hlc` wall clock inside the newest complete entry, not the file time. The machine writes it when it publishes; a file time can change when the store copies or rewrites a file.
- **Cost:** journals are read only for origins that could get a finding: the file list of `segments/`, then the last 64 KiB of the newest file, cancellable. A missing or unreadable journal, or no complete entry, is unknown and never silent. A newest file that was just opened and is still empty also reads unknown.
- **12 hours:** a publishing machine attests `sync: false` only while it briefly lags, and its newest entry is minutes old. A night without edits stays below the limit. m08 is at about 7 days. The reason is in the policy (`publication.reason`).

## Files (under `…/🚢️fleet-status/🖥️hosts/`, staged)
`🧬️schema/🔣️.json`, `🟦️.ts`, `⌨️command/🟦️.ts`, `🧪️tests/🧫️receive-only.json` (5 new cases), `🧪️tests/🔇️receive-only.py`, `🧪️tests/🔇️receive-only.test.ts` (also runs the oracle and a real-file tail test), `🧪️tests/🟦️.test.ts` and `📇️summary/🧪️tests/🟦️.test.ts` (new `tail` port).

## Checks
| Check | Result |
|---|---|
| Python oracle on the staged cases | exit 0 |
| Relative imports of the staged files resolve in stage or live | 27 checked, 0 unresolved |
| TypeScript tests (red before, green after) | **not run** |
| Typecheck | **not run** |

## One command
```sh
cd /Users/ueli/Documents/semio && H="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🖥️hosts" && nice -n 15 repo stage test ~/.local/share/semio/silent-machine-stage -- "$H/🧪️tests/🔇️receive-only.test.ts" "$H/🧪️tests/🟦️.test.ts" "$H/📇️summary/🧪️tests/🟦️.test.ts"
```

## Found on the way, not changed
The live `🖥️hosts/🧪️tests/📇️summary.test.ts` dies on loading: it imports `hostsSummaryV1` and `hostsSummaryLineV1`, which `🖥️hosts/📇️summary/🟦️.ts` does not export. It is left out of the command.
