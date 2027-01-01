- **What it changes:** the tool that writes a workspace's `members` adds only what its own Mac made. Stage `cargo-membership-knows-what-the-fleet-removed-stage`, 16 files (2 new), type check without an error located in them. Approved by the coordinating session; lands after the quiet of 31 December, or at once if the wrong list comes back.
- **Why** (read: journals and newest store snapshot): the four old folders of en1997 and en1998 have no delete anywhere; their last event is a `put` by `g1-m04` on 20 December. Only the hub lacks them. So g1-m01 and g1-m07 listed them again from disk.
- **The rule:**
  - An unlisted folder is added only if this Mac sent it first since its last delete, or nobody has sent it. Every other one is held and named once, in English and German, with the machine that sent it first and the command `repo run @semio-tech/cargo-workspaces:members-write`.
  - A listed one is taken out only when the tool writes for another reason, and only if the fleet listed it once, its newest list does not, and it was deleted or sent first by another Mac. An entry the fleet never listed stays.
  - When only leftovers or only the order differ, nothing is written. New entries go in without moving the others, so the finding `order` is gone.
  - Store unreadable: only what git already holds is added. No file is deleted on any Mac.
- **The 6 `wfc` crates of g1-m20** (bitmap, grid2d, grid3d, shared, wfc2d, wfc3d; replayed in a scratch tree with the secured list, not run on g1-m20):
  - g1-m20 made them and nobody else sent them, so its tool adds all 6. In the same write the 4 old entries of en1997 and en1998 go, and every other entry keeps its place.
  - Started from the list as secured, which already holds the 6: nothing is written, because only leftovers differ, and the 4 stay until the fleet's right list arrives.
  - If they are sent before g1-m20 runs the tool, they stay its own: it sent them first.
  - On every other Mac they are held and named (`g1-m20`) until the list of g1-m20 arrives.
- **`🧩️component` removed on g1-m20 but not yet sent:** the tool cannot tell this from a file that has not arrived. It **stays listed**, the tool says so, and Cargo refuses the workspace until the delete is sent or the entry is taken out by hand. The secured list already lacks it, and the tool does not put it back (the folder is gone). This behaviour is not new.
- **Two Macs, or a person who moved:** the folder belongs to the Mac that sent it first. On any other Mac, also one that changed it since, it is held and named; its author adds it there, or by hand. A hand-added entry stays.
- **What this costs:** a folder another Mac made and never listed is added by nobody else. A package moved on another Mac is struck here at its old place and its new place is left to the mover's list.
- **Who runs write mode** (read: `git grep` in the agent settings, `.devcontainer`, `.github`, `.mcp.json` and the ticket folders of this month): no script or hook does. Two error messages tell the reader to run it, and Nx has the target `members-write`. What ran it on g1-m01 and g1-m07: not known; inferred, someone followed one of those messages.
- **Correction of 1 January, 08:55, to "who runs write mode":** the tool also writes by itself. `healCargoMembershipV1` runs in the preparation of a cargo call through repo (🦀️cargo/🟦️.ts:831) and publishes the member lists in write mode, unless the Mac says it is behind. So any such cargo call for the hub on a Mac with leftover folders brings them back. That fits g1-m18 at 07:52 and 08:39; the call itself was not seen.
- **Speed** (one run each, real store, load about 45): nothing unlisted: as before. Four leftovers: the query 2.6 s, before 6.1 s. One new own crate: 0.6 s, before 0.04 s (measured before the last change, which reads all journals for an unlisted folder). The fleet's list: 0.4 s.
- **Not covered:** if journals were compacted, the first sender of an old folder can be unknown and the newest sender counts. If the fleet's newest list is itself wrong, listed leftovers stay.
- **Tests:** 82 pass in six suites in a scratch copy; without the change the leftover and store cases fail. Sealed, queued at 20:28 and not run yet: `…-6edd0667-1798745285380` (the stage, 10 files) and `cargo-membership-live-comparison-stage-e3b0c442-1798745285581` (live as it is, the four other suites). Those four suites (`🛰️fixture-children`, `🧪️tests`, `🪆️nested-owners`, `🪆️ownership`) are **not yet compared case by case**.

## Landing in four steps (one version; each step only when all Macs have the one before)

Stages `cargo-membership-step-1-stage` to `-step-4-stage`, each `after` the one before and carrying the earlier files, so it can be tested alone. Sums by `stage-sum.py`.

| Step | Sum | Own files (below `📚️library/🗂️workspaces/`) | Holds after it |
|---|---|---|---|
| 1 | `96132359126381ca…` | `📖️texts/🔣️.json`; `🤝️shared-worktree/🔁️replica/🪦️deletion-query/🟦️.ts`; `🧪️tests/🟦️.ts` and `🛰️fixture-children` (sandbox mend, carried into 2 to 4) | as before |
| 2 | `ed3a0fa984013062…` | `🦀️cargo/🧭️membership/🟦️.ts` (still with the `order` type); tests `🪦️deleted` (3 files), `🛬️not-arrived` (2) | another Mac's folder is held |
| 3 | `53b39245c1f0884c…` | `🦀️cargo/🟦️.ts`; `🧪️tests/🧫️fixtures/🧭️membership`; tests `🛬️arrived` (2), `🪦️retire` (2) | no re-sorting, listed leftovers go |
| 4 | `06dd0be9462f4f9d…` | `📖️texts` (the `order` entry goes), `🧭️membership/🟦️.ts` (the type goes), its `🧬️schema` and contract tests (3) | clean |

**Own, never sent texts** (decided by the coordinating session, their lines unchanged):
- Joined: g1-m06 `11804580610f` and `d5d15f325036` (two preparation messages, en and de); g1-m17 `55bd00abe6ab` (`retireCargoWorkspaceMembersV1`, which nothing calls yet, with a test of its own in `🪦️retire`).
- Not joined, g1-m20 `4c6d834d751a`. Run with and without the line: while behind, a really new crate of this Mac stays out either way, so only one of the two conditions holds.
  - en: Your line returns the written list before any folder is read, so while a Mac is behind nothing is added, not even a crate that is really new there, with or without your line. It was not joined: the tool already adds nothing while behind, so only the reading of folders would be saved.
  - de: Deine Zeile gibt die geschriebene Liste zurück, bevor ein Ordner gelesen wird; solange ein Mac zurückliegt, kommt also nichts hinzu, auch kein dort wirklich neues Crate, mit wie ohne deine Zeile. Sie wurde nicht übernommen: Das Werkzeug trägt im Rückstand ohnehin nichts ein, gespart würde nur das Lesen der Ordner.
- Not joined, g1-m02 `3a1d737e704a`.
  - en: Your line hands the preparation child a `diagnosticSink` that live's capture function does not have, and drops the writing of its error output after success, so that output would be lost. It was not joined; please send it together with the change that adds the option, if you have one.
  - de: Deine Zeile gibt dem Vorbereitungsprozess einen `diagnosticSink` mit, den die Capture-Funktion auf live nicht kennt, und streicht das Ausgeben seiner Fehlerausgabe nach Erfolg, sodass diese verloren ginge. Sie wurde nicht übernommen; schicke sie bitte zusammen mit der Änderung, die die Option einführt, falls du sie hast.

**Two suites under the strict lock** (`🧪️tests/🟦️.ts`, `🛰️fixture-children`): the shared helper took `<checkout>/.cache/test-sandbox`, which is live in the sealed line; live's text is the same, so this is an old fault. Both now set `SEMIO_PRIVATE_REPOSITORY_PARENT` to the helper's own short folder (`privateRepositoryShortParentV1()`, below `/tmp`) unless it is set. A `/var/folders` temporary folder is too long (the helper then silently falls back to the checkout). Probed under the write lock: the private root lands in `/private/tmp/sg/`. The two suites themselves were not run by me. Steps 2 to 4 carry `🪦️deletion-query` too (unchanged from step 1), so they are not under the ordinary lock by themselves.

**Follow-up, two tests that fail on live already** (causes read from the code, not run):
- "membership discovery compiles bounded matchers …" counts constructions of `Bun.Glob` by replacing it; the publisher builds matchers through `GlobV1`, whose adapter may hold the original class, so the count would not see them.
- "current physical workspace admissions …" requires every live workspace list to equal what is on disk, so it fails whenever a list names a folder a machine does not have (today the paid-window crate on the hub).

The stages `cargo-membership-knows-…`, `-in-steps-` and `-in-steps-joined-` are replaced by the four steps.


## The write into the live store (31 Dec, ~22:0x, by reading only)

- Chain: the two suites -> fixture child (`prepareCargoFixtureV1` / `captureCargoFixtureV1`) -> `withRepositoryCargoPreparationV1` -> `withRepositoryCompilerRuntimeEntriesV1(codeRoot)` -> `publishBuildSourceClosureV1(snapshot, contentStoreDirectoryV1(codeRoot))` -> `ContentStoreV1.put` -> `utimesSync` on an existing content (🏛️sealed/🌳️state/🟦️.ts:32; the `try` cannot help against a kill).
- The child already runs from source; no promoted `repo` is involved. `codeRoot` is the live checkout (`cargoPreparationFixtureEnvironmentV1`).
- Writes of the same call into the same store: new contents (`contents/.tmp`, rename, mkdir), then `leaseContentsV1` -> `implementation/leases/<pid>.<hex>.json`, removed on release.
- No suite-only mend: `codeRoot` is also where the preparation and compiler-ingress programs are started and admitted from (`cargoPreparationProgramRootV1` refuses links), so moving it needs a copy of their source closure.
- Product change proposed, not made: `withRepositoryCompilerRuntimeEntriesV1` takes the store's repository apart from the code root, and `withRepositoryCargoPreparationV1` passes its `workspace` (the private repository in the fixtures; the checkout otherwise). Files: 🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts, ⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts.
- Stages unchanged, sums as above. Nothing run (hub-calm.py ended 1).
