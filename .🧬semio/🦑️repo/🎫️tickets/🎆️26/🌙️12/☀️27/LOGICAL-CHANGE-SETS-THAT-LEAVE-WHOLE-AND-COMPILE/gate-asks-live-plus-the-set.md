# The gate asks "does it build on live plus my set" (1 January 2027)

Two stages, both on live (`round-6-landing-2` is landed). H = `~/.local/share/semio/`.

1. `gate-names-what-is-missing-stage` (19 files): the cheap check. No worker.
2. `gate-asks-live-plus-the-set-stage` (5 files, `after` the first): the worker gets the sent versions plus the set.

## How it was (read)

- `change publish` asked the closure (`missingHalvesV1`) over `liveViewV1`: this disk minus the daemon's list of unpublished new files. Anything else on the disk counted as "there". So the check was wired, but over the author's disk.
- The cargo source was copied from this disk. An unsent `buffer.rs` travelled to the worker, and the compile was green.
- A root list of a virtual workspace owns no crate, so it asked for zero checks.
- The settling pass has the same view (disk minus that list). It has no tree over the journals.
- `repo land apply` never asked `missingHalvesV1`: nothing in `🚉️land` imports it. I found no stated reason. A landing is judged on workers over live plus the stage.

## Part one: the function

Module `🧩️change-group/🚦️gate/🧩️named/🟦️.ts`. No disk, no worker, no checkout.

```ts
type GateViewV1 = { has(path): boolean; text(path): string | undefined; locks?(): readonly string[] };   // locks: every Cargo.lock live holds
type GateSetV1  = ReadonlyMap<string, string | null>;                                                    // null: deleted
type GateNamedV1 = { holds: boolean; kind: "member"|"target"|"module"|"export"|"feature"|"workspace-line"|"lock"; file; line; name; path; fresh: boolean };
gateNamedMissingV1(live, set, facts = typescriptFactsV1): readonly GateNamedV1[]
```

`fresh: false` means live lacked it already. Filter on `fresh` to see what the set brings. The parser of TypeScript is the only thing it imports from outside.

The command (`📮️sent/🟦️.ts`, `gateWholeV1`) calls it with the sent tree as live. Only then does it look at this disk: what the disk has and the sent side lacks is offered ("add it?"); the rest "neither has". A file the set names that never left this machine is refused also when live lacked it before.

- **"Sent"**: the newest journal version. For a path no journal names: the version in git's index. Untracked and unnamed: not there. Journals incomplete, or a blob missing: refused as not knowable.
- **The cure**: `repo land change publish --add-named` or `publish <file>`. It adds the named files to the set, checks again, and adds what those name, until nothing more (bound: 256 members of a set). Without the option nothing is added.
- **Names nobody gives**: the names check already judged both directions. It only looked at the wrong tree (this disk). It now reads the sent tree.
- `mod r#type;` is read.

## Part two

The cargo source is selected from the sent tree; members are written over it; a file with unsent edits travels as its sent text; a never sent file not at all. A set with a manifest also has Cargo load its workspace (through its lightest member where no other check does), and a load error is red.

## What holds a set back, and what is a hint (the rule is the effect: only where cargo stops other crates)

| finding | holds the set back |
| --- | --- |
| a listed member without its manifest | yes |
| a path dependency without a manifest in a crate cargo loads, also through a workspace line such a crate takes | yes |
| a member without any target | yes |
| `workspace = true` without its line, in a crate cargo loads | yes |
| the same three in a manifest nobody reaches; an unused workspace line with a missing path; a missing `[lib]` or `[[test]]` path | hint |
| module, include, import, export, feature, lock, anything not looked up | hint |

A hint is printed, is data in the result (`hints: [{path, kind, namedBy}]`, also `--json`) and is appended to `🗑️generated/change-guard/<machine>-hints.jsonl`. To add a file: `repo land change publish <file>` or `--add-named`.

**Lock.** The new check never holds a lock. The older cargo check of the worker port still does, and it is live: `🚦️gate/🛰️fleet/🟦️.ts` live lines 124 to 126 (gap or already unfit lock, by reading) and 141 (Cargo's own refusal under `--locked`). Not changed: without it that workspace would leave with no compile at all, which is more than this case.

**Part two.** A red check whose every error says that something is lacking and names the left-behind file (or its module or name) lets the set leave; the hint then ends "It does not compile without it." One other error and the set is refused as before (`gateExplainedV1`). The limit: an error rustc words differently stays a refusal.

## What `publish <file>` and `--add-named` refuse

| never sent | how it is seen |
| --- | --- |
| outside the checkout | the path, and the real path behind links; a link itself |
| below `.cache` or `.git` | path and real path |
| git ignores it | the root `.gitignore`, as the sync reads it |
| a private key | name (`id_rsa`…, `.env`, `.pem`, `.key`, `.p12`, `.pfx`, `.jks`, `.keystore`) or a `PRIVATE KEY` header; the content is never printed |
| older than what the sync knows | this disk holds an earlier version the journals name, or another machine's newer version was sent after this file was last written; conflict holds were refused before |

**Not closed: an unsent text that exists only on another Mac.** Nothing on this machine can see it. The sync's stale-writer rule is what protects it then. `begin`, `add` and the sync daemon are unchanged: the daemon sends every shared file by itself, a key that git does not ignore included.

## The older checks that still hold (live lines, not changed)

- Closure: `✍️change/🟦️.ts:23,45,123` over `🧳️closure/🟦️.ts:99`: a file, include, path, feature or imported name that is not on this disk (or is on the daemon's unsent list).
- Names: `🚦️gate/🟦️.ts:180-184` over `🚦️gate/🏷️names/🟦️.ts:18-30`: an import of a name or file the set removes, or a newly imported one this disk does not give.

### The trial (cargo 1.100.1, scratch workspaces without dependencies, `repo capacity run --memory=1024`, 10:16 to 10:19)

`other` and `user` are members; `newc` is the new crate.

| case | `metadata --no-deps` | `check -p other` |
| --- | --- | --- |
| 1 `newc` not listed, nobody depends | ok | ok |
| 2 not listed, `user` depends by path | ok | ok |
| 3a/3b not listed, inherits an existing line | ok | ok |
| 3c not listed, inherits a missing line | ok | ok (`-p newc` does not match) |
| 3d the same, `user` depends by path | fails | fails |
| 4 a member takes a missing line | fails | fails |
| 5 member without any target | fails | fails |
| 6 `[lib] path` missing | ok | ok (`-p newc` fails) |
| 7 `[[test]] path` missing | ok | ok |
| 8 path dependency missing | fails | fails |
| 9 unused `[workspace.dependencies]` line with a missing path | ok | ok |

So a missing member-list line stops nobody else. Cargo's words for case 4: "failed to load manifest for workspace member `…/user` … error inheriting `newc` from workspace root manifest's `workspace.dependencies.newc` … `dependency.newc` was not found in `workspace.dependencies`".

Cases 6, 7 and 9 stop no other crate, so they are hints. Cargo's words for case 5: "no targets specified in the manifest"; for case 8: "failed to load manifest for dependency `gone`".

## How it is switched

Landing the stage switches the part on. Both act only where the guard switch (`🛡️guard/🔣️.json`) says `asked` or `hold`, as the gate does today. Part one works without part two and without any worker.

## How to run the dry cases against it

The first stage named wins a file, so part two comes first:

```
cd FAST-LANDINGS-AND-TESTS
nice -n 10 bun switch-morning-cases.ts --dry --stage=gate-names-what-is-missing-stage
nice -n 10 bun switch-morning-cases.ts --dry --stage=gate-asks-live-plus-the-set-stage,gate-names-what-is-missing-stage
```

## The seven sets of the morning (measured about 09:30, approximate; module, export and lock are hints since)

I could not rebuild live of each minute. I used live as it was while I ran (it moves), each set's files at their base, then the set. Where the fix had arrived since, I hid it again by hand ("simulated").

| case | named | how |
| --- | --- | --- |
| hub-member-without-manifest | yes | member manifests hidden |
| drawing-members-without-manifest | write-support and write-pdf | manifests hidden. `session-tests` is not named by the set's texts |
| drawing-again | yes | live as it was |
| puzzle-line-missing | locks yes; the workspace line only in the switch trial and the vectors | the line had arrived |
| nest-without-lock | yes | one line removed from the hub's lock |
| acoustic-source-left-behind | **not `analysis_buffer.rs`** | the set's `lib.rs` adds `coverage_record` only and that is named. `analysis_buffer` is named by `frequency_response.rs`, which is not in this set |
| stage-cache-name-not-handed-on | yes | the export renamed away in the view |

Please run the function over the real view of each minute; that is the proof I could not make.

## Limits

- Workspace members given by a pattern are not seen by the function (the view lists no folders).
- Rust `use` names are not checked; only the compiler does that.
- A plain `mod x;` with an attribute or inside an inline module is not judged.
- Locks: every lock that holds the crate is read. A lock of another workspace that already lacked a line for that manifest is taken as not kept, and nothing more is said about the pair. This can hide a real one.
- A new dependency can name several locks at once (puzzle set: 8 lines). They are real for `--locked`, but some of those locks may not be kept by anybody. This is the part most likely to be too strict.
- Gitignored files are never "sent". A new import of a generated, gitignored file outside `🗑️generated`, `target`, `node_modules` and `.cache` can be refused by the names check (assumed; I did not search for such imports).
- A change older than the journals and newer than this Mac's git index would be read as the index version (assumed rare).
- A name that nobody exports, on this disk either, is refused by the closure before the gate is asked. Its sentence now says the name: `pair/two.ts: missing stage (pair/one.ts).`
- A file the sync refused to send counts as sent if a journal names it.

## Cost (measured here, loaded machine)

The function on the real sets: 0.1 to 11 s (reads from disk, two passes, every `Cargo.lock`, the TypeScript parser on large files). The command adds one pass over this disk when something is found, one `git ls-files -s`, and hashes of the named files. Only names of the set's files are looked at, one step deep; bound `maximumNames` = 8192 with a message. No tree walk beyond what the cargo source selection did before.

## Tests and what was run (last text)

Sums, as `../FAST-LANDINGS-AND-TESTS/stage-sum.py <stage name>` gives them (fast-landings compares with these): part one `d3384e98f9f7dd0b8ed80099b6e24c5e66a2c960a64dc548ecd64af0808275a4` (20 files), part two `74052f0d6845315f2777661ad42db6f760a77260b048300963f1aab46f585e9c` (7 files).

New: `🚦️gate/🧩️named/🧪️tests` (19 vectors and a Python oracle), `🚦️gate/📮️sent/🧪️tests` (8), `🧩️change-group/🧪️tests/🔐️take.test.ts` (7 refusals), `🚦️gate/🧪️tests/🪞️laid.test.ts` (4, part two). Existing expectations: none changed. The two `named-source…` cases of `switch-morning-cases.ts` now expect a held set; it leaves with a hint.

By scratch scripts with a small stand-in for `bun:test`: all of these and the 20 old cases of `fleet.test.ts`; syntax of all files; a copy of the dry cases. Not run: `bun test`, a type check, a worker, cargo on the repository.
