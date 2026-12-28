# 🛫️ `dev playground … --check`

One report with everything a start would refuse later, under two minutes, no compiler. New module `🎛️commands/🛠️dev/🚦️preflight` (nothing loads it yet); the `--check` flag and the automatic run before the cut are a list (`🧾️edits/playground-check.json`), applied when allowed. Until then: `repo <module>/📜️script.ts <variant> <renderer> <profile> [--cut=<dir>] [--language=en|de]`.

| Check | Stop it covers | Built on |
|---|---|---|
| `catalog` | variant withheld (channel) | `generatePluginRegistryReport`; repair `repo components describe <ids>` |
| `storage` | image short at a gate | stage and batch growth ledgers of the compiler image against its free bytes and the host |
| `graph` | half a change in a workspace | `lockCheckV1` on hub, framework, root; the cut and the live tree |
| `size` | crate over its boundary | `limitsMeasureCrateV1` over the closures of engines, emitter, components |
| `source` | missing crate, mount, function, declaration | `referenceCheckV1`, `modulePathFindingsV1`, production files only |
| `typescript` | name imported but not exported; start child unloadable | the bundler links every entry without running it |

Every check runs even when another fails; a check that cannot run says so (`warn`).

## Live tree read by a start
By reading `📸️prepared/🟦️.ts`: a start without `--source-cut-digest` generates the catalogue and runs cargo preparation on the live tree and captures the cut afterwards. `--check` therefore checks live and, with `--cut`, the cut.

## The list
`🧾️edits/playground-check.json` edits only `📜️script.ts` (every start loads it): before the command is dispatched, `🚪️gate` runs the check; `--check` ends there with 0 or 1, a normal start stops on a refusal. A start with `--source-cut=<digest>` checks the live tree at that point, not the cut; the cut's folder is not known yet.

## Not checked
- Storage is a forecast from this machine's growth ledgers, not from the planned units; the engines' compiles have no ledger.
- `source` reads production files of library and build targets; code behind `cfg` of a target is read too.
- The emitter and component closures follow path dependencies only; registry crates are in the lock.
