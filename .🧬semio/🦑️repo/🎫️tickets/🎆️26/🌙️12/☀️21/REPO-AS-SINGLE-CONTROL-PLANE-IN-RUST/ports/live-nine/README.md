# 🎒️ The nine patches that do not wait for the chain

Check only: `bash ports/live-nine/apply.sh`. Apply: `bash ports/live-nine/apply.sh --apply` (from the ticket folder). No patch deletes a file, so no delete headers are needed. The back-up of the 19 files lies in `🗑️generated/live-nine-before/`, new files are named in `new-files.txt` there.

Type check (tsc, three areas, errors compared with unpatched live, same copy): install 339/339, tests 338/338, host 2/2, no new error. The first run found errors in two patches, fixed in the patches: `funded-plan` declared `mandatoryMegabytes` three times and missed `mandatoryPlan` on `HostRequestV1`; the preflight test compared a `string` with a literal union. Not type-checked: the 274 importers outside the changed files (the public changes only add).

## Tests to run on live, one at a time (`M` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`, `H` = `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity`)

- `M/🩺️preflight/🧾️install/🧪️tests/🟦️.test.ts`
- `M/🕸️graph/🕰️generations/🧾️owner-records/🛡️bounded-read/🧪️tests/🟦️.ts`
- `M/🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests/🟦️.ts`
- `M/🌐️remote-execution/🧪️tests/💽️disk/🟦️.ts`
- `M/🌐️remote-execution/🛰️sidecar/🧪️tests/🌗️foreign-wait/🟦️.ts`
- `M/🌐️remote-execution/🛰️sidecar/📉️file-events/🧪️tests/🟦️.ts`
- `H/🧪️tests/💰️funded-plan/🟦️.ts`, `H/🧪️tests/🚪️gate.test.ts`, `H/🧪️tests/🚪️gate/🟦️.ts`, `H/🧪️tests/📐️estimates/🟦️.ts`
- `H/🧪️tests/🔁️current-decision/🟦️.ts`
- `H/🧪️tests/⛓️growth-loan/🟦️.ts`
