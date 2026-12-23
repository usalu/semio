# Drafts for lower framework crates (not compiled, not run, not placed)

Production gap: `with_snapshot_authority` (plugin `🚪️io/🛂️authority/🪶️snapshot`) installs only the retirement recipient, so any snapshot value that needs Work or construction is refused on the component path. `IoOwners::run` installs all three.

`P` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`, `R` = `🧰️framework/🔨️modules/📡️replication/🔗️causal/🔀️transition`.

| Draft | Target | Kind |
|---|---|---|
| `authority.rs` | `P/🚪️io/🛂️authority/🪶️snapshot/🦀️.rs` | replaces the file |
| `authority-test.rs` | `P/🚪️io/🛂️authority/🪶️snapshot/🧪️tests/🦀️.rs` | new (beside the existing `🧫️fixtures`) |
| `history-fold-index-from-value.rs` | `R/🔁️fold/🗂️index/🦀️.rs` | replaces the `FromValue for HistoryFoldIndex<String,V>` impl (line 296 on) and appends a test module |
| `fold-decode-test.rs` | `R/🔁️fold/🗂️index/🧪️tests/🔁️decode/🦀️.rs` | new |
| `fold-decode-fixture.json` | `R/🔁️fold/🗂️index/🧪️tests/🧫️fixtures/🔁️decode/🔣️.json` | new |

## Manifest changes (`P/🚪️io/📦️packages/🦀️rust/Cargo.toml`, crate `semio-plugin-abi`)

```toml
[dependencies]
semio-framework-job-receiving = { path = "../../../../../../../🔨️modules/🧵️job/🛬️receiving/📦️packages/🦀️rust" }

[dev-dependencies]
semio-framework-value-ordered = { path = "../../../../../../../🔨️modules/🌱️value/🗂️ordered/📦️packages/🦀️rust" }
```

`history-fold-index` needs no new dependency (`serde_json` and `semio-framework-trace` are already dev-dependencies).

## Authority design

- Work ceiling: `items + copy_bytes + capacity_bytes` of `child` (the original grant after the operation frame), saturating. No wire field. It is per turn, because `with_work_recipient` resets the baseline. Whether some legitimate operation needs several units per byte is not proven; if a run shows `WorkLimit` on a legitimate value, derive the factor from the work-demand functions.
- Construction: the job driver `OriginalJobConstructionDriver` over `child`, as in `IoOwners::run`. Its receipts are added to the ticket's progress. Check by test that they do not double-count `run.progress()`.
- Lifetime: both authorities are locals around the one operation inside `scoped_maximum`, so they end before `detach`. The compiler and the test still have to confirm that no construction action survives a refusal (the authority's `Drop` would assert).
- Close: decode recipients whose retirement needs a separate failure birth are now driven with `close_original_birth_step`; before, `close_retirement_recipient` refused them. No work or construction loan is lent while closing, matching `IoOwners::retire`.
- Cancellation still comes from the progress observer (`ready` is constant `true`).

## Who shares the bug

The four call sites (`P/📣️macros/⚛️wp4-reactor/🦀️.rs` lines 152, 176, 432, 443) are expanded by every `plugin_exports!` and `extension_exports!` invocation. Whether a given artifact actually refuses depends on whether its codec asks the lent native control for Work or construction. Files with an invocation (80, one is the host test component):

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧪️testing/🧩️component/📦️packages/🦀️rust`
- `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧩️component`
- `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📖️dictionary/🧩️component`
- `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🏗️bim/🧩️component`
- `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧠️logic/🧩️component`
- `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🔤️primitive/🧩️component`
- `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧮️math/🧩️component`
- `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📃️list/🧩️component`
- `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/🧩️component`
- `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📝️text/🧩️component`
- `✏️s/🔌️plugins/🏭️process/🧩️extensions/🔩️metal/🧩️component`
- `✏️s/🔌️plugins/🏭️process/🧩️extensions/🪵️wood/🧩️component`
- `✏️s/🔌️plugins/🏭️process/🧩️extensions/🤖️robotic/🧩️component`
- `✏️s/🔌️plugins/🏭️process/🧩️extensions/🧱️concrete/🧩️component`
- `✏️s/🔌️plugins/📐️cad/🧩️extensions/🏢️aec-building/🧩️component`
- `✏️s/🔌️plugins/📐️cad/🧩️extensions/📐️spatial-shape/🧩️component`
- `✏️s/🔌️plugins/📐️cad/🧩️extensions/🏛️aec-building-structure/🧩️component`
- `✏️s/🔌️plugins/📐️cad/🧩️extensions/🔥️aec-building-energy/🧩️component`
- `✏️s/🔌️plugins/📜️imperative/🧩️extensions/🧠️logic/🧩️component`
- `✏️s/🔌️plugins/📜️imperative/🧩️extensions/📣️effect/🧩️component`
- `✏️s/🔌️plugins/📜️imperative/🧩️extensions/🧮️math/🧩️component`
- `✏️s/🔌️plugins/📜️imperative/🧩️extensions/🎮️control/🧩️component`
- `✏️s/🔌️plugins/📜️imperative/🧩️extensions/📝️text/🧩️component`
- `✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🪵️beams/🧩️component`
- `✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🧱️slabs/🧩️component`
- `✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🪟️windows/🧩️component`
- `✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural/🧩️component`
- `🌎️hub/🧩️compositions/🔱️trinity/🧩️component`
- `🌎️hub/🧩️compositions/📸️remodel/🧩️component`
- `🌎️hub/🧩️compositions/🖨️raster/🧩️component`
- `🌎️hub/🧩️compositions/🌊️flow/🧩️component`
- `🌎️hub/🧩️compositions/🏭️process/🧩️component`
- `🌎️hub/🧩️compositions/📕️norm/🧩️component`
- `🌎️hub/🧩️compositions/📕️norm/🧩️extensions/📒️energy/🧩️component`
- `🌎️hub/🧩️compositions/📕️norm/🧩️extensions/📙️eurocode-materials/🧩️component`
- `🌎️hub/🧩️compositions/📕️norm/🧩️extensions/📓️eurocode-structural/🧩️component`
- `🌎️hub/🧩️compositions/📕️norm/🧩️extensions/📗️eurocode/🧩️component`
- `🌎️hub/🧩️compositions/📐️cad/🧩️component`
- `🌎️hub/🧩️compositions/🎪️demonstrator/🧩️component`
- `🌎️hub/🧩️compositions/🧱️block/🧩️component`
- `🌎️hub/🧩️compositions/🕸️dag/🧩️component`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️component`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️component`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️shards/7️⃣1.7/👁️viewers/🧩️component`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️shards/7️⃣1.7/✏️editors/🧩️component`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️shards/4️⃣1.4/🧩️component`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🛠️cad/🧩️component`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔤️text/🧩️component`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🏠️bim/🧩️component`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/💼️office/🧩️component`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/💼️office/🧩️xlsx-prototype`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🧿️semio/🧩️component`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🎵️media/🧩️component`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔺️mesh/🧩️component`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🖼️image/🧩️component`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔢️binary/🧩️component`
- `🌎️hub/🧩️compositions/💡️reasoning/🧩️component`
- `🌎️hub/🧩️compositions/🎬️sequence/🧩️component`
- `🌎️hub/🧩️compositions/✒️writer/🧩️component`
- `🌎️hub/🧩️compositions/🎞️animate/🧩️component`
- `🌎️hub/🧩️compositions/🪐️space/🧩️component`
- `🌎️hub/🧩️compositions/🌀️procedural/🧩️component`
- `🌎️hub/🧩️compositions/🌿️vcs/🧩️component`
- `🌎️hub/🧩️compositions/🌍️gis/🧩️component`
- `🌎️hub/🧩️compositions/🀄️wfc/🧩️component`
- `🌎️hub/🧩️compositions/📜️imperative/🧩️component`
- `🌎️hub/🧩️compositions/🏙️bim/🧩️component`
- `🌎️hub/🧩️compositions/🪵️sourcing/🧩️component`
- `🌎️hub/🧩️compositions/🗒️note/🧩️component`
- `🌎️hub/🧩️compositions/📋️forms/🧩️component`
- `🌎️hub/🧩️compositions/🏛️architect/🧩️component`
- `🌎️hub/🧩️compositions/🎥️shooting/🧩️component`
- `🌎️hub/🧩️compositions/➗️mathematical/🧩️component`
- `🌎️hub/🧩️compositions/📏️layout/🧩️component`
- `🌎️hub/🧩️compositions/🧩️puzzle/🧩️component`
- `🌎️hub/🧩️compositions/🏗️fem/🧩️component`
- `🌎️hub/🧩️compositions/🖍️draw/🧩️component`
- `🌎️hub/🧩️compositions/📖️playbook/🧩️component`
- `🌎️hub/🧩️compositions/💠️lowpoly/🧩️component`
- `🌎️hub/🧩️compositions/🔋️energy/🧩️component`

## Noticed, not changed

`P/🧬️schema/🪶️sqlite/⚠️refusal/🧪️tests/🟦️.ts` expects the authority source to contain `state.progress.checked_add(run.progress())?`. The current source does not (it says `progress.checked_add`), so that expectation looks already failing; not run.
