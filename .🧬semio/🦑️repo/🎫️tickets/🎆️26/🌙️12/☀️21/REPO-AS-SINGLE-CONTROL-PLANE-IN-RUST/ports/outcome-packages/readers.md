# 🔎️ Readers that decide by the text of a message

Read-only audit of the working copy against the packed state before the clean-up, 2026-12-23. Nothing was built or run. The search was by markers and vanished sentences inside `🧰️framework/🛍️products/🦑️repo/🔨️modules`, so it is not an exhaustive proof.

Paths are relative to that folder. `LB` is `📚️library/🏗️build`, `G` is `LB/🕸️graph`. "Base" means before the clean-up. Line numbers are those of the working copy at audit time.

## Broken and unclear

| # | Verdict | Reader | Searches for | Writer now | Package | Smallest clean fix |
|---|---|---|---|---|---|---|
| 1 | broken | `G/📥️load/🛟️owner-isolation/🟦️.ts:28` `registryFaultReasonV1` (rows in `G/🧬️schema/🔣️.json:105`), `G/📥️inference/📦️project-nodes/🏊️project-farm/🟨️.mjs:251`, `G/📥️load/🧭️registry-follow/🟦️.ts:20` `vanishedOwnerRootsV1`, `G/🧬️schema/🔣️.json:125` | prefix "Native execution contract requires a native project owner: " and "Build owner manifest absent: <path> (required by" | `G/📥️inference/🧱️project-assembly/🟨️.mjs:423` throws `graph.native-owner-required` with **no values**: `{target}` stays literal and the manifest path is lost. The Rust writer (base `targets.rs:324`) is typed too | P14b | pass `{target, manifest}`; decide by `error.fault.code` and `fault.values.manifest` |
| 2 | broken | `G/🧬️schema/🔣️.json:117` (registry-follow prefix) and `:126` (snapshot refresh, read by `G/📥️load/🩹️snapshot-refresh/🟦️.ts:5`) | "Native dependency has no Cargo manifest: <path>" | `G/📥️inference/🦀️native-manifests/🟨️.mjs:244-245`, `G/🏭️native-producer/native.rs:162,175`: `graph.cargo-manifest-missing` / `graph.cargo-dependency-manifest-missing`, "The Cargo manifest X is missing…", path now workspace-relative | P14b | match both codes and read `fault.values.manifest`; the snapshot no longer learns which file it lacks until then |
| 3 | broken (narrow) | `G/📥️load/🛟️owner-isolation/🔁️revalidation/🟨️.mjs:8-11` `transientWithheldReasonV1` | `transientReasons` fragments, now only in `reason.values.detail` (base: the whole sentence) | `LB/📥️inputs/🎯️precision/🟦️.ts:606` `graph.precision-program-changed` (value `path` only). Base sentence matched "changed while"; now the owner stays withheld after `revalidateAttempts` | P14b | add `transientCodes` to the policy and match `reason.code` |
| 4 | unclear | `G/📥️load/🧭️registry-follow/🟦️.ts:15` `pendingOwnerRootsV1`, `G/📥️inference/📦️project-nodes/🌐️owner-pool/🟦️.ts:301` `ownerPoolFailureClassV1`, `G/🧬️schema/🔣️.json:97` | "Native dependency has no build project owner: " | `G/🏭️native-producer/native.rs:201`, `assembly.rs:120`, `📥️inference/🦀️native-manifests/🟨️.mjs:353`: all `graph.native-dependency-unowned`. No writer of the sentence is left. The JS writer already missed these readers in base (it wrote a machine line); only the Rust sentence matched | P14b | match the code and `values.dependency`. To settle whether anything changed in behaviour: was Rust producer stderr ever fed to these readers? The sibling prefix "Canonical native dependency owner required: " still has its writer (`owner-discovery/🟨️.mjs:476`) |
| 5 | unclear (latent) | `🤝️shared-worktree/🔁️replica/🟦️.ts:4087,4227` | `Fleet segment (\d+)\.jsonl of .* is corrupt at byte (\d+):` | TS writer `🤝️shared-worktree/📒️journal/🟦️.ts:739-740` is unchanged, so **safe today**. The Rust sentence is now "…is corrupt at byte {byte}. Detail:" (no colon after the number; base had one) | P15 | if Rust journal text can ever reach the replica, restore the colon or pass origin/segment/byte as fields |

**Settled (P14b, third pass; not built, not run):**

- Row 1, settled: both writers pass `{target, manifest}` (`project-assembly`, `targets.rs`); the registry rows name the fault code; `vanishedOwnerRootsV1` reads `values.manifest`. The catalog-discovery writer of "Build owner manifest absent: " was still a bare English sentence; it now throws `graph.cargo-manifest-missing`, so that prefix is gone.
- Row 2, settled: registry follow and snapshot refresh match `graph.cargo-manifest-missing` / `graph.cargo-dependency-manifest-missing` and read `values.manifest`. Owner failures now carry `fault` per owner, also across the farm reply.
- Row 3, settled: `transientCodes` in the policy; the fragments without a writer ("time out", "modified during", "modified while") and the redundant "während des lesens geändert" are removed.
- Row 4, settled: no JavaScript reads output of the Rust producer, so the pattern, `ownerPoolFailureClassV1` and their test sentences are removed. Open, as in base: the JavaScript writer's `graph.native-dependency-unowned` is not followed by the registry (matching that code in the policy would do it).
- Row 5, settled: the colon is back in the journal and backlog English sentences, with a test in `📒️journal/🧪️tests/🟦️.ts`.
- Vanished-sentence tests, settled: they assert code and values; `graph.generated-output-imported {producer, importer, output, phase}` reports importer, phase and output again. `compare-cli.json` has no consumer (left in place). `🎯️source-demand/🟦️-orig06.ts` and the other `-orig06` copies were not touched.

## Proof per package

Counts are reader sites traced by marker search.

- **P9** (tickets, backlog, observations, launcher): one reader group, `readyStaleLauncherPatternsV1` in the sidecar ("this is the launcher only", "Source binding required", "registry handoff refused" and German), is safe because `launcher/📥️install` was not converted and writes the same bytes.
- **P10** (MCP, installation, test-file, scheduler): three readers (`🔬️test-file/🌐️remote/🟦️.ts:67`, `🔬️test-file/🏃️run/🟦️.ts:353`, `verification/🟨️.mjs:251`) are safe because the vanished cargo-phase sentences are now read as phases 76/77 by `cargoDeadlineExpiredV1`, the remaining "deadline refused|exhausted" writers are unchanged, and the installation regex names both languages.
- **P11** (dashboard, fleet, inventory, preferences): no production reader of its sentences was found; only tests read them.
- **P12** (developer tools): one reader, the former `startsWith("Nested Cargo ")`, is safe because it now checks the class `NestedCargoRefusal`.
- **P13** (library and service crates, capacity): about eight reader groups (broken `⏱️watch`/`🏃️sweep` queue lines, compile-health retry list and round filter, resident plan `[capacity]` filter, sidecar capacity-wait and product-lane lines, `evidence.rs:25` temp-fail) are safe because every searched marker has the same number of writers as in base and the line format `[capacity] {label} · {message}` is the base format.
- **P14** (rustc gate, Cargo command and session): three readers (compile-health "Repository Cargo ingress unavailable", sidecar `[stale-binary-contract]`, sidecar product-lane wait) are safe because the German wording was added to the list, the marker stays at the end of the last line and the wait lines keep their words.
- **P14b** (graph): about eight reader sites, **not all safe** (rows 1 to 4); safe are `RUST_REFUSALS` (now keyed by fault code), resident failure `plan-too-heavy`/`owner-too-heavy` (writers unchanged), `implementation-oversized:` (writer unchanged), the "Canonical native dependency owner required" alternative and the "Build owner manifest absent" writers in `owner-discovery` and `🥀️stale-manifest`.
- **P15** (sources, snapshots, journal, fleet readers): about eight reader sites (canary in Rust and TS, newer-code, two replica regexes, reinstall flight, source-in-flux list) are safe because the journal keeps "Closed fleet event", "unsupported event version" and English `Display`, and the source sentences exist unchanged in both languages.

## Safe readers, short

| Reader | Why |
|---|---|
| canary `🚦️canary/🦀️.rs:248`, `🟦️.ts:172`; `🆕️newer-code/🟦️.ts:77` | English journal markers kept |
| canary transient patterns; "self-check …" prefixes (`supervise/🦀️.rs`, `supervisor`, `attester`, `update`, `canary.ts`, `attest.ts`); "local snapshot:" | writer counts unchanged |
| sidecar `🚦️ready` provider-missing, no-space, holder-wait, heartbeat, waiting, source-transient, external-stop lists | writer counts unchanged |
| compile-health retry list; `[capacity]` filters | markers unchanged |
| reinstall `flight/🦀️.rs:156-162`, `reinstall/🦀️.rs:295`, source-in-flux | both languages unchanged |
| remote offload `📊️counters/🟦️.ts:31-35` | detail prefixes unchanged |
| fleet-collect, cache-images, typecheck, sweep, store-refusal, `why.ts`, heavy-questions markers | writer counts unchanged |
| exact comparisons in TS ("Resource lease timed out: …" and the like) | writer counts identical |
| doctor "No such file", healer "connection refused", mesh "not set", git and OS output | foreign text |
| `repo-mcp:install` | argument words, not messages |
| `[repo cargo]` / `[schema …]` token readers, law scanners over source | not sentences |

## Tests that assert vanished sentences

Would fail (they check what a writer now says differently):

- `G/📥️inference/🎯️target-policy/🧪️tests/🔣️.json` (11 rows) and `LB/🏃️execution/🧪️tests/🟦️.ts:24`: "Repository target execution contract refused".
- `G/📥️inference/🦀️native-manifests/🧪️tests/🦀️cargo-go/🟦️.ts:100,102`: "Native dependency has no Cargo manifest: …".
- `LB/🧪️tests/🕸️graph/🎯️source-demand/🟦️.ts:145-147` (also `🟦️-orig06.ts:143`) and `LB/🧪️tests/🧫️fixtures/🕸️graph/🔣️.json:5229,5249`: "Generated task cannot consume its own output: {json}". The typed fault carries only `producer`; `importer`, `phase` and `output` are no longer reported.
- `LB/🧪️tests/🧫️fixtures/🕸️graph/🔣️.json:1373`: "Generator target has no project owner".
- `LB/📥️inputs/🎯️precision/🧪️tests/🛤️router/🔣️.json:87` (read at `🟦️.ts:104`): "names no package or path".
- `📚️library/🧪️tests/🧫️fixtures/🤖️agent-client-configuration/🔣️.json:291` (read at `🧪️tests/🤖️agent-client-configuration/🟦️.ts:64`): "a flag or an environment variable".

Stay green but hide rows 1, 2 and 4 (they feed a reader a sentence nobody writes):

- `LB/🧪️tests/🕸️graph/🕓️pending-crates/🟦️.ts:31-50`, `LB/🧪️tests/🕸️graph/🧭️registry-follow/🟦️.ts:18,62`
- `G/📥️load/🩹️snapshot-refresh/🧪️tests/🟦️.ts:18-60`, `G/📥️load/🧭️registry-follow/🧪️tests/🟦️.ts:31`, `G/📥️load/🛟️owner-isolation/🧪️tests/🟦️.ts:364`
- `G/📥️inference/📦️project-nodes/🌐️owner-pool/🧪️tests/🟦️.ts:463`, `🏊️project-farm/🧪️tests/🚧️no-inline/🟦️.ts:19,150`, `G/🕰️generations/🧾️owner-records/🔁️verifier-loop/🫧️overlay-read/🧪️tests/🟦️.ts:82,111`

Also: `LB/📏️incremental/🏎️bench/🧪️tests/🧫️fixtures/compare-cli.json` still says "Cannot read the report" and "objectives are over budget"; no consumer of this file was found.

## Not covered

- Code outside `🦑️repo/🔨️modules` (apps, other framework modules) as readers; `.github`, `.devcontainer` and the root `🧪️tests` showed no message readers.
- Stored or sent `reason`/`error`/`message`/`detail` fields and digests or dedup keys over sentences were checked only where a marker search led to them.
- Test assertions built from fragments shorter than four words, or computed at run time.

# 📦️ Second part: stored fields and outside readers

Read-only, 2026-12-23, same two copies. Nothing was built or run. `FW` is `🧰️framework`; other paths are as above. No program was found that now decides wrongly, by a stored text or by an exit number.

## Broken and unclear

| # | Verdict | Writer → reader | What happens | Smallest clean fix |
|---|---|---|---|---|
| 1 | broken (text only) | `LB/🗓️scheduler/🎟️ticket/lifecycle.rs:190` `reason: error.to_string()` (`Error::Work(io::Error)`) → ledger event via `transition.rs:122,181` → status summary `💾️store/🦀️.rs:180` | a carried fault prints "English / Deutsch"; `reason()` keeps 300 UTF-16 units of the first line (schema `maxLength` 300), so a long sentence loses the German half, and both are stored for a reader who chose one | give the ledger event the fault's `code` and `values` (as graph `reason` rows do) and render at the reader; keep the text only for foreign errors |
| 2 | unclear (narrow) | dashboard `🌐️web/🦀️.rs:72,88,188,194` `{"error": …say(k.voice)}` → `🧠️kernel/🤝️peer/🦀️.rs:98,113` of another machine | `kernel.voice` is the voice the peer's server was started with and the request names no language, so a server started with one language answers every peer in it. Settles it: is a language-bound peer server supported? | send the caller's language with the peer request, or add `code` and `values` to the reply |

**Settled (2026-12-23, not built, not run):**

- Row 1, settled: the ledger's `reason` is either a string (foreign error) or `{code, values, en, de}` (schema `Reason`: 8 values, 300 units per string), written by `transition.rs` and by `reasonOfV1`. Both sentences are stored because no reader links every crate's fault table, so a reader picks its language instead of wording from the code. `status --json` shows the object; no human view shows a reason. A row in the old shape is a string, which the schema still admits: it is read and shown as foreign text, two languages and all, and nothing fails. The lines `exit N` and the job-ended line stay plain text. Cases: `🎟️ticket/🧪️tests/reason.json`.
- Row 2, settled: a peer reply carries `fault: {code, values, en, de}` beside `error` (`Message::reply` / `Message::from_reply` in the outcome crate); the calling kernel and the web page word it in their own language, the gateway forwards it. No shared table is needed, for the same reason as in row 1. Cases: `console-native-action-outcomes.json`.
- Doctor repair `reason`: row `repo.doctor.lease-registry-missing`.
- Language of a remote `row.error`: the caller's. The request carries `language`, the worker runs `repo test-file` with `SEMIO_LANGUAGE` set to it, and only `SEMIO_TEST_LEVEL` and `SEMIO_TEST_SERVICE_ORIGIN` are forwarded over it. Nothing to fix.

Cosmetic, safe for readers (nothing decides by the text): owner-pool note `cause` is cut at 300 (`G/📥️inference/📦️project-nodes/🌐️owner-pool/🟦️.ts:45`, fed by the two-line graph message; the only production reader found asks whether a note exists, `🔬️inference/🟨️.mjs:59`); `🏊️project-farm/🟨️.mjs:258` cuts the same message at 200 for a progress line; the daemon writes "[semio] not started: …" into a session log in the owner's voice (`🧠️supervisor/🦀️.rs:1390`), which every later viewer reads; `LB/🏗️build/🩺️doctor/🔎️probes/🦀️.rs:296` still stores one English sentence as a repair `reason` (unchanged from base, not converted).

## Evidence per area

| Area | Counts | Result |
|---|---|---|
| A, search | 550 changed source files; 279 added lines that write a message-like field through a fault or formatter, plus a 200-line full-file pass over changed files | — |
| A, graph `reason` rows (generations, withheld notices, source sets) | typed `{code, values}`; 16 values of 4096 characters enforced by both writers (`native-producer/🦀️.rs:79`, `📖️texts/🟨️.mjs`) and by the generations schema; readers render per language | safe |
| A, dashboard `node.error`, `row.message`, coordinator `Warning.message` | both languages in one unbounded string as before; readers test presence only (`workmodel.js`, `🪟️view`, `📡️fleet/🫀️activity`) | safe |
| A, bounded schema fields | about 100 bounded `reason`/`message`/`detail`/`cause` fields listed; those traced to a changed writer (doctor probe `reason` 300, headroom message 128, run progress `detail` 256, scheduler `reason` 300) clip before storing | no schema refusal found |
| A, audit and breaker records | `🏠️local-outputs` writes `reason` code plus `text.en`/`text.de`; delete-breaker writes reason name plus both texts | safe |
| A, hashes and dedup keys | 0 sites found that hash or deduplicate by a rendered sentence, other than the `values.detail` inside graph reasons (foreign error text, as before) | safe |
| B, outside readers | 118 files outside the repo modules invoke or name a `repo` command (tests, `✏️s` and docstrings included); `.github`, `.devcontainer`, root `📜️script.ts`, `package.json`, cargo toolkit, journeys, MCP staging and gate, scale publication | every one tests `0` / non-zero or passes the number through; no sentence reader found |
| B, TS refusal exits | `FW/🔨️modules/🏃️process/🏗️build/🗣️language/🚨️error/🟦️.ts`: class `refused` went 1 → 3, `unavailable` is new (69); other classes keep their numbers | no reader comparing 1 for a refusal found |
| B, exit readers inside the modules | 11 `status === port.unavailable`/`worker.*` fallbacks (75, and 74 for "changed"), snapshot worker `1\|2\|75`, inventory `65\|75`, lease probe `2` plus reason `cargo.native-lease-invalid-request`, land gates `0\|5\|75` and `3`, `🔄️reexec` 75, sidecar `0\|75`, replica launchers `74\|75` | writers still give these numbers |

## Still uncovered

- Message fields written by unchanged files that only receive a changed error type, outside what the full-file pass saw.
- `🤝️shared-worktree` bounded `reason` fields written by TypeScript (mesh, supervisor, status) were not traced to whether any now receives a Rust sentence.
- Outside `🦑️repo`, the search for exit and text readers was by patterns (`repo` invocations, numeric comparisons); a number or command assembled at run time would escape it.

## Strings with both languages (23 Dec)

The stage-cause patterns look for `Repository installation unavailable`, which stays; the sentence after the colon is new and is only passed on by `worker-status`. The remote-cache fixtures that expect `Closed remote cache contract required` test the TypeScript twin, which is unchanged. The profile test that expects `Expected SEMIO_REPO_PROFILE=…` also tests the TypeScript twin.
