# Residuals, round 11 (2026-12-20 17:00 CET)

## 5. Healer re-enables a deliberate sync-off (fixed in the tree; running healers need a mesh restart)

Who: the audit `<store>/v1/fleet/heal/audit/g1-m10.jsonl` holds the only `sync-on` rows of the fleet: 2026-12-20 01:08:44 `g1-m10 -> g1-m04 sync-on started` (state `sync-paused`, 650 min) and 01:08:45 `done` with `was: off`. No row ever names g1-m05; m05 was switched on by something else that leaves no healer row (a mesh call by a person or session, a rebaseline, or a rejoin: not established). Other rows for m04 are `escalate` (listing `sync-on` among the actions tried) and `restart-ready`.
Can it recur: yes, from every healer process that started before this fix. The healer runs inside the long-lived `fleet-mesh` service of each machine with statically imported modules, so a service started earlier (m10: 14:25) still has the old rule: pause older than 2 h, 3 attempts per 6 h, 30 min apart. The fresh pause (hand-set by the sibling session) is below 2 h old, so the earliest recurrence is 2 h after its mtime unless the services restart before.
Fix (schema first): `SyncSwitch.intent` (`deliberate`|`temporary`, replica schema), mesh `facts.sync.intent`, healer loop rule: only a pause declared `temporary` is ever switched on; `deliberate`, unmarked, or any unknown word give the new state `sync-held` (no action, no loop restart, no report). `setSyncEnabledV1` and the mesh `sync-off` write `deliberate` by default; `repo replica sync --off --intent=temporary` is the only way to allow the healer. m04 and m05 need no marker write: their unmarked pause is held (fail closed). `why-not-ready` now says "synchronisation held off" instead of "readiness loop not running" for a stale record of a held peer (healer renews `heal/loop/<peer>.json` state `sync-held` every 10 min).
Optional marker (operator, not run): on m04 and m05 `repo replica sync --off --intent=deliberate --worktree <worktree>` (m04 runs frozen code without the flag: write `{"version":1,"enabled":false,"intent":"deliberate"}` to `<worktree>/.cache/f/sync.json`, keep the pause).
Operator step to close the window for old healers: restart the `fleet-mesh` service on every healer machine (g1-m10, m07, m12, m18, m22, m06, server ...), not done by me.
Verified: loop test 13 pass (new: deliberate, unmarked, unknown-word pauses never produce a mesh `sync-on` over six rounds), Python oracle exit 0 with 5 new fixture cases, mesh tests 57 pass, why-not-ready test 11 pass (new case), replica sync-switch test pass. Rust twin of the verdict edited, NOT compiled: `cg.sh test ... healer` fails in unrelated `semio-framework-value` (E0432).
Residual: m05 is also judged for `restart-replica`/`restart-ready` by healers (audit rows today); those do not touch sync.

## 1. g1-m14-93/-96 "Case-sensitive host filesystem required for a directory partition": already fixed
Source: `💾️storage/📁️directory/🟦️.ts` `allocateNativeDirectoryV1` threw `refusals.caseInsensitive` on a case-insensitive APFS host path. Today 07:54 the schema gained `foldSafeRefusals` (caseInsensitive included) so allocation records `caseFold: insensitive` (fold-safe) instead. Last of 100 sightings on m14: 2026-12-19 23:37; m14's current workspace failure is another one (`fixed.dmg` busy after 120 s). Test: `bun test ./…/📁️directory/🧪️tests/🟦️.ts -t "fold|insensitive"` 2 pass.

## 2. g1-m04-60 "Closed directory meter request required": code skew of the frozen checkout
16 sightings 12-20 06:59 to 07:50. The stack names `📁️directory/🟦️.ts:171` and `🧱️fixed/🟦️.ts:515` of m04's checkout; in the current tree the throw is at line 110 and line 171 is elsewhere, and every current caller (`💾️storage/🟦️.ts`: reserve, recheck, quote, commit with integer requestBytes) fits `MeterRequest`. Test `🧾️quote/🟦️.test.ts` 3 pass. Nothing to fix; m04 needs its tree resynced by the sibling.

## 3. json-reach checker: fixed
Cause: `landJsonReachV1` removed a re-declared binding from its list only when the token before it was `const`, `let` or `var`, so `const a=1, schema={}` (second or later declarator) and destructuring patterns kept the shadowed import and produced false rows (earlier worked around by a rename).
Fix: new exported pure `landDeclaredNamesV1(tokens,start)` reads the whole declarator list after `const|let|var` (comma-separated declarators at bracket depth 0, object and array patterns with renames, defaults and rests, type annotations, end at `;`, a closing bracket of the scope, or a new statement after a finished initializer) and every declared name leaves the import map. `TokenV1` of `🔭️scan` is now exported for it.
Vectors: `🧪️tests/🔣️json-reach-shadow.json` (15 cases: comma chains of const/let/var, patterns, rests, defaults, annotations, ASI, and non-shadows such as a comma inside a call or a destructuring key). Oracle: the TypeScript 5.9.3 parser (`ts.isVariableDeclaration` binding names) must agree with the fixture's expected row count, and the checker must match it. Test: `bun test --timeout 200000 ./…/🚉️land/🧪️tests/🧾️json-reach/🟦️.ts` 7 pass (6 before).
Scan once over `🧰️framework` (21858 scripts, test and fixture folders excluded, `json-reach-scan.ts`): 0 findings.
Residual: shadowing stays file-wide (any declaration of the name in the script drops the import), not block scoped; a computed destructuring key `{[k]:v}` is read as an array pattern.

## 4. Divergence detector paths and Bun twin heads.json: NOT DONE
Reason: the sibling session is changing replica publish and follow code right now (coordinator instruction); the detector and the Bun twin replica engine sit on that code, so an edit now would collide. Left for a later round.

## Files changed (exact, 25, plus this report)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🔁️loop/🧬️schema/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🔁️loop/🟨️.mjs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🔁️loop/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🔁️loop/🧪️tests/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🔁️loop/🧪️tests/🐍️.py`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🔁️loop/🧪️tests/🧫️fixtures/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🟨️.mjs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧬️schema/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⌨️command/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/📖️texts/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧪️tests/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧪️tests/🐍️.py`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧪️tests/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🩺️why-not-ready/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🩺️why-not-ready/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🩺️why-not-ready/🐍️.py`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🩺️why-not-ready/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🩺️why-not-ready/🧪️cases.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧾️json-reach/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🔭️scan/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧪️tests/🧾️json-reach/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧪️tests/🔣️json-reach-shadow.json`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SELF-IMPROVING-WORK-FLEET-WITH-WORKER-BLOCKER-REPORTS/residuals-round11.md` (created)
