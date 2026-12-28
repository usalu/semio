# 🧹️ The 60 old type errors beside landing group 1

Source: `🗑️generated/group-1-fast.log`, read on 2026-12-27. `L` = `📚️library`, `G` = `L/🏗️build`, `P` = `🧰️framework/🔨️modules/🏃️process`. None of the 60 is in a file of `check-group-1-stage`; all are on live. Dates are the last commit that touched the side named (`git log -1`), so they date the change, they do not prove it caused the error. `50d29c53c11` is today's archive commit.

## Program files: can it go wrong at run time?

| File | Errors | Run time | What | Sides (last change) | State |
|---|---|---|---|---|---|
| `L/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🚧️gate/🟦️.ts` | 5 | **REAL fault, silent** | `layout.gate` and `uploader.deniedMaximumBackoffMilliseconds` are not in the fleet schema and never were. `join(root,"fl",undefined)` throws inside a `try`, so no gate is ever written or read; `uploadDeniedV1` is always false. The uploader never calls `denyGateV1` either, and its test uses two more values the schema lacks. | gate.ts 17 Dec; schema 24 Dec | **not repaired**: a half-landed feature. Owner: unit-cache fleet uploader. Adding the two keys would silence the compiler and leave the gate dead |
| `P/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🟦️.ts` | 8 | no | `staged` was typed as the promise, the value is awaited; `custody.control` after the kind check; names indexed through a union (all twelve exports exist) | use 27 Dec; receipt reader 22 Dec | repaired there: in `partition-delete-guard-stage` (remote-cache-exec); text kept in `cleanup-command-types.ts.txt` |
| `L/🏃️process/🟦️.ts` | 3 | only with a policy without `compilerConfiguration` (it would already throw) | optional field passed as required; `silent` read on the narrowed-away variant | use 27 Dec; policy 23 Dec | repaired: explicit refusals, `closing.kind` |
| `G/📸️snapshot/🟦️.ts` (774, 780, 786) | 4 | no | `refreshing` **does** arrive (the ports are spread on); only the parameter type was narrower | same commit 27 Dec | repaired: parameter type |
| `G/🚪️door/📜️script.ts:11` (`bootstrapRoot`) | 1 | no | the `.mjs` reads it; only the `.d.mts` lacked it | 21 Dec | repaired in the `.d.mts` |
| `G/🔬️test-file/🏃️run/🐹️go/🟦️.ts:62` | 4 | no | `capabilities` is typed `object`; `launches` exists at run time | use 21 Dec; envelope 9 Dec | repaired: a run-time check |

## Test files

| File (errors) | What | Sides | State / owner |
|---|---|---|---|
| `G/⚙️operations/…/📦️requirements.test.ts` (1), `G/🚉️land/🎭️stage-run/🔒️lock/…` (1), `L/🎛️commands/🛠️dev/📸️cut/🔗️dependencies/…` (1), `G/📏️incremental/…` (1), `G/🦀️test-rust/…/retained-client` (1) | a fixture string compared with a narrower type | 6–25 Dec | repaired: the type argument of `expect`, assertions unchanged |
| `…/🛰️remote-operation/…/sealed-receive.test.ts` (1) | `it.return?.()` needs its argument | 21 Dec | repaired |
| `G/📸️snapshot/🧪️tests/🟦️.ts` (1) | untyped callback parameter | 27 Dec | repaired |
| `G/🦀️cargo-closure/🧪️tests/🧰️direct` (3) | fixture rows with optional keys | 18 Dec | repaired: the helper drops absent keys |
| `L/🎛️commands/🗂️registry/🧪️tests` (4) | gives a `flight` port the program no longer has: **ignored**, the real in-process flight always ran | test 22 Dec; program 17 Dec | repaired: stub removed |
| `P/📦️artifacts/💾️cache/🧹️retirement/🧪️tests` (4) | calls the receipt reader with 3 arguments and without `await`; it became async with a lease control. **The test checks a promise and is likely red** | test 17 Dec; reader 22 Dec | owner: native funded storage |
| `P/🎛️owned-execution/📥️capture/🧪️tests/⏱️deadline` (1) | passes `deadline`, which the capture does not have: **ignored**; the hung child would not be killed | test 15 Dec; program 17 Dec | owner: owned execution (feature missing in the program) |
| `P/🏗️build/🗣️language/📣️progress/🧪️tests` (1) | `foreignProgress` is missing in the fixture | fixture 20 Nov; test 17 Dec | owner: build language (fixture data lost) |
| `P/💾️state/🧪️tests` (1) | compares a number with the string the database returns | test 18 Dec; program 15 Dec | owner: persistent state |
| `G/🌡️host-capacity/…/🏁️lingering-run` (5) | imports `processExistsV1`, `processZombieV1` and a `settle` port that do not exist | test 17 Dec; relay 9 Dec | owner: host-capacity relay (program part never landed; the file cannot load) |
| `G/🌡️host-capacity/🧪️tests/🟦️.ts:204` (1) | history rows lack `peakChargedBytes`, `pressured` | 19 Dec | owner: capacity (the value changes what the assertion means) |
| `G/🏡️resident/…/🧭️native-fallback` (4) | fake ports no longer have the shape of the client's ports | test 21 Dec; client 23 Oct | owner: resident client |
| `G/🧹️cache-gc/…/🎭️stage-overlays` (4) | expects a ledger root `overlays`; it is in `overlay-collector-stage`, not landed | test 17 Dec; ledger 27 Dec | owner: overlay collector |

## Seen additionally (new importers once the files above change; old, on live)
`🔌️backends/🍎️mounted-image` test (1), `🧹️cleanup/🎛️command/attached-inactive.test.ts` (1, a missing export), `🪦️funded-retirement/wiring.test.ts` (3: it uses other names; the program has the three operations as `resumeFundedChild`, `requireFundedRetirementCompletion`, `finishFundedChild`, all in the same commit `d9a463a0f42`, 21 Dec), `📸️snapshot/…/📦️packed-manifest` (1), `🧯️dependency-heal/🧪️tests` (2). Owners: native funded storage, snapshot, door.

## Result: `live-red-2-stage` (20 files, on `check-group-1b-stage`; also the `await` repair, the capture deadline and the exit of the lender helper)
34 of the 60 are repaired with one or two lines each, no cast and no `any` (8 of them in `partition-delete-guard-stage`); of the 26 others, the 4 of the cache retirement test are now repaired too. Type check of both stages: **0 new**, 34 old (26 of this list and 8 seen additionally).

**Also in it:** the owned-execution neutral-input law. The one input outside the list is `🧰️framework/🔨️modules/📁️filesystem/🔐️private-directory/🪟️windows/🟦️.ts`, imported by `P/🏗️build/📜️run-record/🟦️.ts` since 17 Dec (`95907161be5`). It is a framework filesystem module with only Node imports, so it is a neutral folder: added to the list.

**Tool rebuilds:** no changed file is compiled into a Rust tool. The TypeScript build sources (`📸️snapshot`, `L/🏃️process`, the door's `.d.mts`, the Go runner) are recaptured from source as after any edit.

**Run in a scratch copy:** requirements, cargo-closure, retained-client, dependencies link, registry (the one touched test) pass; owned execution: the neutral law now passes, one other case fails with and without the change; the stage lock test fails both ways for want of a pinned cargo. Not run: snapshot, incremental, sealed-receive, the Go runner.
