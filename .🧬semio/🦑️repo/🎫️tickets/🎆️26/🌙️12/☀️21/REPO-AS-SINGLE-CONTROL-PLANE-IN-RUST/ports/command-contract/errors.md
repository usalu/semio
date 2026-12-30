# 🩹️ From finished sentences to typed faults

`M` = `🧰️framework/🛍️products/🦑️repo/🔨️modules`, `O` = `M/⌨️cli/🚥️outcome`.

## Rule
1. A library returns `Fault` (crate `semio_framework_repo_outcome`): a stable code and named values, no sentence.
2. The sentence in both languages is made at the edge (command, MCP, dashboard) from the crate's own table.
3. A condition only a defect can produce is `Fault::internal(code, detail)`: no table row; the edge says
   "Internal error, please report: {code} at {place}. Detail (English): {detail}" / "Interner Fehler, bitte melden: …".
   The place is taken from the call (`#[track_caller]`).

**Which class?** Reachable = a person can get there by ordinary use: their input, their files, the environment, the
network, another program, a full disk, a missing tool. Internal = only a mistake in repo's own code gets there
(a protocol between two of our own processes, a value we built ourselves). In doubt: reachable.

## Recipe for one crate
1. Claim the crate. Add `semio-framework-repo-outcome` to its manifest (and the lock entry).
2. Schema first: add `Faults` to the crate's policy JSON: `"<area>.<crate>.<condition>": {"outcome", "en", "de"}`.
   One code per condition, not per call site; what differs between sites goes into `{named}` values.
   `outcome` is a key of `O/🔣️.json` and decides the exit code. German is a written sentence, not word for word.
3. In the library: `pub fn phrase(code: &str) -> Option<Phrase<'static>>` reading that table; every
   `Result<_, String>` becomes `Result<_, Fault>`. Values are data (paths, names, numbers, field names), never
   words to translate. The text of an OS or third-party error goes into `{detail}`, introduced by "Detail:".
4. At the edge: `fault.say(voice, lib::phrase)` for a whole message, `fault.text(language, lib::phrase)` when it is
   a value inside an outer sentence rendered per language; `fault.outcome(lib::phrase).exit()` for the exit code.
   `voice` comes from the invocation; only where there is none, `Voice::of_process(args)`.
5. Test first: `🧪️tests/🩹️faults.json` (input, code, outcome, values, en, de), a Rust test that produces the fault
   and compares, plus the check that every code in the source has a row, and `🧪️tests/🐍️.py` as the independent
   renderer. Update tests (TypeScript too) that compare the old sentences.
6. `python3 -I O/🧪️tests/🐍️.py --shrink`; the list must only get smaller. `--crates` shows per crate how many
   listed places are left and how many internal faults were declared.

## Model: the Cargo provenance receipts
Crate `M/📚️library/🏃️process/🦀️cargo/🛤️native/🧾️receipts`. Already in the tree: the shared cases
`🧪️tests/🩹️faults.json` and oracle `🧪️tests/🐍️.py`. The change of the existing sources is prepared as exact
replacements in `receipts.py` → `receipts.json` (beside this file), applied with
`python3 -I convert.py receipts.json --apply` in turn 8 (it needs the table rows, so the oracle passes only then).
It shows: codes with `{name}` values, OS errors as detail, seven internal faults, an outer sentence with a fault
inside (the Cargo session), and the test that every code has a row. Until turn 8 it has not been compiled.

## Sentences at a command edge
Where the code is itself the edge there is no `Fault`: the sentence is written where it is printed or returned,
`invocation.voice().say("English", "Deutsch")`, or `Voice::of_process(&[])` where no invocation is at hand.
A test that compares the English text keeps working because the English wording stays.
Finished example: the repo-cli verbs in `top.py` → `top.json` (about 100 of the most seen sentences, applied after
the turn-8 groups). German uses the established terms: Schalter (flag), Arbeitskopie (checkout), Befehlsgruppe
(compound), Replik (replica), Zurückstellen (defer); identifiers, subcommands and value keywords stay as typed.

## Who does which crate
`packages.md`: seven packages of about 125 places, one per owner of turns 9 to 15, no crate twice
(`packages/P9.md` … `P15.md`, made by `packages.py`).

## Places still to do
The law cannot judge a class from a string: every listed place counts as reachable until it is converted or declared
internal. The columns below are a sorting aid made by `places.py` (per line in `errors-places.tsv`): `internal?` is
a keyword guess to be decided by whoever converts the crate; `printed` are sentences written directly to a stream,
which need a table row at that edge and no `Fault`. `.` is code outside any crate package. Text in folders whose
crate has several manifests is counted once, at the nearest package folder.

<!-- places -->
| Crate (below `M/`) | reachable | internal? | printed | total |
|---|---|---|---|---|
| `🔌️mcp` | 59 | 2 | 1 | 62 |
| `💻️client/🔌️mcp/📥️installation/🧬️generation` | 59 | 0 | 0 | 59 |
| `📚️library/🏗️build` | 43 | 3 | 10 | 56 |
| `🎫️tickets` | 44 | 1 | 0 | 45 |
| `⌨️cli/🧭️repo-cli/🚦️verbs` | 40 | 0 | 0 | 40 |
| `🔗️graphql/🗄️fs-context` | 0 | 0 | 32 | 32 |
| `🎛️dashboard/🌀️daemon` | 31 | 0 | 0 | 31 |
| `📚️library/🔍️discovery` | 26 | 1 | 0 | 27 |
| `📚️library/🏃️process/🦀️cargo/🛤️native/📸️capture` | 23 | 2 | 0 | 25 |
| `🎛️dashboard/⚙️preferences` | 23 | 1 | 0 | 24 |
| `🧩️providers` | 23 | 0 | 0 | 23 |
| `📚️library/🏗️build/🕸️graph/🏭️native-producer` | 22 | 0 | 0 | 22 |
| `.` | 15 | 1 | 5 | 21 |
| `⌨️cli` | 7 | 0 | 14 | 21 |
| `📚️library/🏃️process/🦀️cargo/🛤️native/🖼️image-shards` | 20 | 0 | 0 | 20 |
| `📚️library/🏗️build/🌡️host-capacity/⌨️command` | 16 | 0 | 2 | 18 |
| `🎛️dashboard/🎮️registry` | 16 | 0 | 0 | 16 |
| `📚️library/🎛️commands/🧩️os` | 16 | 0 | 0 | 16 |
| `📚️library/🏗️build/📥️source/🔏️closure/🧱️materialization` | 16 | 0 | 0 | 16 |
| `🔗️graphql` | 14 | 2 | 0 | 16 |
| `🚀️launcher/📦️workspaces` | 16 | 0 | 0 | 16 |
| `🧪️test` | 11 | 1 | 4 | 16 |
| `🎛️dashboard/🎛️console/🧠️kernel` | 15 | 0 | 0 | 15 |
| `📚️library/🏗️build/🩺️doctor` | 15 | 0 | 0 | 15 |
| `🤝️shared-worktree/🔁️replica/🔄️native` | 13 | 0 | 0 | 13 |
| `📚️library/🎛️commands/🧬️schema/🪞️parser-projection` | 12 | 0 | 0 | 12 |
| `📚️library/🏃️process/🦀️cargo/🛤️native/🧾️receipts` | 10 | 2 | 0 | 12 |
| `📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🧭️ownership` | 11 | 0 | 0 | 11 |
| `📚️library/🏗️build/🎚️mode/🦀️profile` | 10 | 1 | 0 | 11 |
| `📚️library/🏗️build/📏️incremental/🏎️bench/📊️compare` | 10 | 1 | 0 | 11 |
| `📚️library/🏗️build/🕸️graph/🦀️rust` | 10 | 1 | 0 | 11 |
| `📚️library/🏗️build/🚢️fleet-status/📥️readers` | 11 | 0 | 0 | 11 |
| `🖥️server/🎛️coordinator` | 9 | 1 | 1 | 11 |
| `🎛️dashboard` | 7 | 1 | 2 | 10 |
| `🎛️dashboard/🧱️invocation-catalog` | 10 | 0 | 0 | 10 |
| `📡️events` | 9 | 1 | 0 | 10 |
| `📚️library/⚖️laws/🧰️direct-tool-spawn` | 1 | 0 | 7 | 8 |
| `📚️library/🏗️authoring/🎮️command` | 8 | 0 | 0 | 8 |
| `📚️library/🏗️build/🩺️doctor/🔎️probes/📦️dependencies` | 8 | 0 | 0 | 8 |
| `🤝️shared-worktree/🔁️replica/🏃️daemon` | 8 | 0 | 0 | 8 |
| `📚️library/🏗️build/🩺️preflight` | 7 | 0 | 0 | 7 |
| `⌨️cli/🔌️mcp-verb` | 6 | 0 | 0 | 6 |
| `📚️library/🎛️commands/🔧️setup` | 5 | 1 | 0 | 6 |
| `📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready` | 6 | 0 | 0 | 6 |
| `📚️library/🏗️build/🧮️task-model` | 5 | 0 | 1 | 6 |
| `🔎️search` | 6 | 0 | 0 | 6 |
| `🎛️dashboard/🎛️console/🛂️gateway` | 5 | 0 | 0 | 5 |
| `🎛️dashboard/🏛️repo-domain` | 2 | 1 | 2 | 5 |
| `📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🔎️scan/🔐️digest` | 5 | 0 | 0 | 5 |
| `📚️library/🎛️commands/🧬️schema` | 5 | 0 | 0 | 5 |
| `📚️library/🎛️commands/🧬️schema/🧬️twin-projection` | 5 | 0 | 0 | 5 |
| `📚️library/🏗️build/🌐️remote-cache/📊️status` | 5 | 0 | 0 | 5 |
| `📚️library/🏗️build/🌐️remote-cache/🛰️fleet/📡️http/🔒️tls` | 5 | 0 | 0 | 5 |
| `📚️library/🏗️build/🌐️remote-execution/📊️status` | 4 | 1 | 0 | 5 |
| `📚️library/🏗️build/🚢️fleet-status/📥️readers/🌍️fleet` | 5 | 0 | 0 | 5 |
| `📚️library/🔍️discovery/🧩️semantic-census` | 5 | 0 | 0 | 5 |
| `📚️library/🔍️discovery/🧾️schema-scope-catalog` | 3 | 0 | 2 | 5 |
| `🎛️dashboard/🎛️console/🪟️view` | 0 | 0 | 4 | 4 |
| `🏠️workspace` | 2 | 2 | 0 | 4 |
| `📚️library/⚖️laws/🧰️direct-tool-declarations` | 0 | 0 | 4 | 4 |
| `📚️library/🎛️commands/🧹️code-style` | 3 | 0 | 1 | 4 |
| `📚️library/🏃️process/🦀️cargo/🛤️native/🌱️seeded-lane` | 4 | 0 | 0 | 4 |
| `📚️library/🏗️build/📊️reporting` | 4 | 0 | 0 | 4 |
| `📚️library/🏗️build/🔬️typecheck/🏭️generated-inputs/📊️observations` | 4 | 0 | 0 | 4 |
| `🧾️yaml` | 4 | 0 | 0 | 4 |
| `⌨️cli/🧭️repo-cli/🚦️verbs/🔁️replica-verbs` | 3 | 0 | 0 | 3 |
| `🎛️dashboard/📚️inventory` | 2 | 0 | 1 | 3 |
| `🎯️goals` | 3 | 0 | 0 | 3 |
| `📚️library/🎛️commands/🗄️stdio` | 3 | 0 | 0 | 3 |
| `📚️library/🎛️commands/🛠️cpp` | 2 | 0 | 1 | 3 |
| `📚️library/🏗️build/🌐️remote-cache/🛰️fleet/📡️http` | 3 | 0 | 0 | 3 |
| `📚️library/🏗️build/🔬️test-file` | 0 | 0 | 3 | 3 |
| `📚️library/🏗️build/🕸️graph/🕰️generations/🪧️door-board` | 3 | 0 | 0 | 3 |
| `📚️library/🏗️build/🚉️land/🎭️stage-run/🔒️lock` | 3 | 0 | 0 | 3 |
| `📚️library/🔍️discovery/🔡️js-regex` | 3 | 0 | 0 | 3 |
| `🤝️shared-worktree/📒️journal` | 3 | 0 | 0 | 3 |
| `🧑️contributors` | 3 | 0 | 0 | 3 |
| `⌨️cli/📇️commands` | 1 | 1 | 0 | 2 |
| `⌨️cli/🧭️repo-cli/🏃️script-runtime/📥️adoption` | 2 | 0 | 0 | 2 |
| `🎛️dashboard/🎛️console/🌐️web` | 2 | 0 | 0 | 2 |
| `🎛️dashboard/📊️fleet` | 2 | 0 | 0 | 2 |
| `🎛️dashboard/🧭️cli` | 2 | 0 | 0 | 2 |
| `📚️library/🏃️process/🦀️cargo/🛤️native/🎰️jobserver` | 0 | 2 | 0 | 2 |
| `📚️library/🏗️build/🚢️fleet-status/🛡️memory` | 2 | 0 | 0 | 2 |
| `📚️library/🏗️build/🛰️serve/⌨️command` | 2 | 0 | 0 | 2 |
| `📚️library/🏗️build/🧰️tool-setup/📋️report` | 2 | 0 | 0 | 2 |
| `🤝️shared-worktree/🔁️replica/👁️watcher` | 2 | 0 | 0 | 2 |
| `🤝️shared-worktree/🔁️replica/🧯️delete-breaker` | 2 | 0 | 0 | 2 |
| `🤝️shared-worktree/🩺️attest` | 2 | 0 | 0 | 2 |
| `⌨️cli/🧭️repo-cli/🎮️command-framework` | 1 | 0 | 0 | 1 |
| `⌨️cli/🧭️repo-cli/🚦️verbs/🌱️replica-join-verbs` | 1 | 0 | 0 | 1 |
| `⌨️cli/🧭️repo-cli/🧰️tools/🚀️exec/🧒️process` | 0 | 0 | 1 | 1 |
| `🎛️dashboard/🎛️console/⌨️terminal` | 1 | 0 | 0 | 1 |
| `🎛️dashboard/🖥️terminal/🚀️launcher` | 1 | 0 | 0 | 1 |
| `📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store` | 1 | 0 | 0 | 1 |
| `📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📇️records` | 1 | 0 | 0 | 1 |
| `📚️library/🎛️commands/📚️examples` | 0 | 0 | 1 | 1 |
| `📚️library/🎛️commands/🧬️schema/🪞️parser-projection/🧱️unowned` | 1 | 0 | 0 | 1 |
| `📚️library/🏃️process/🦀️cargo/🛤️native/⏱️ledger` | 1 | 0 | 0 | 1 |
| `📚️library/🏃️process/🦀️cargo/🛤️native/🏭️generated-sources` | 1 | 0 | 0 | 1 |
| `📚️library/🏃️process/🦀️cargo/🛤️native/🛤️lanes` | 1 | 0 | 0 | 1 |
| `📚️library/🏗️build/🔬️typecheck/📋️plan` | 1 | 0 | 0 | 1 |
| `📚️library/🏗️build/🗓️scheduler/🎟️ticket` | 1 | 0 | 0 | 1 |
| `📚️library/🏗️build/🚢️fleet-status/📥️readers/🔌️context` | 1 | 0 | 0 | 1 |
| `📚️library/🏗️build/🧭️invocation/🗓️schedule/🔑️identity` | 0 | 0 | 1 | 1 |
| `📚️library/🏗️build/🧹️cache-gc/📋️status/⌨️command` | 0 | 0 | 1 | 1 |
| `📚️library/🤖️agent-clients` | 1 | 0 | 0 | 1 |
| `📚️library/🧼️workspace-cleanup` | 1 | 0 | 0 | 1 |
| `🤝️shared-worktree/🔁️replica/🛬️engine-follow` | 1 | 0 | 0 | 1 |
| `🤝️shared-worktree/🔁️replica/🧳️engine-sets` | 1 | 0 | 0 | 1 |
| **110 crates** | 891 | 30 | 101 | 1022 |
