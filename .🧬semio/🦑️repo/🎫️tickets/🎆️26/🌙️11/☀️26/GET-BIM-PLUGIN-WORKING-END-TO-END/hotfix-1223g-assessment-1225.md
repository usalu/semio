# 🩹️ Can the two framework fixes ship on 1223f without a full lane?

**No.** The 1223f objects a relink needs are gone, and a normal Cargo hotfix recompiles 872 of the 952 local packages. Nothing was compiled for this assessment (2026-12-25, reading only).

## The faults in 1223f
Source read: `~/.l/3f08/c/9ab49d65e78f` (the sealed source of 1223f, `components-151.log`).

| # | Fault | Code | State in `ccx` |
|---|---|---|---|
| 1 | The decoder ledger is never credited and ends the plugin ("original metadata receiving scope refused") | `NativeAllocationLedger.owned` only grows; `receiving/🎟️turn` refuses past `isize::MAX` (2,147,483,647) | fixed (`release_decoder_ownership`, `charge_decoder`) |
| 2 | A history with many undone and redone edits may not open | `with_native_receiving_quoted` in `store/🔁️replay/🧬️supersession` and `advance_registry_birth` (`store/🏗️initialization/🔁️replay`) | both use `_exact` (checked) |

`quoted` is also used in the plugin's pack receiving and child-operation unit. Not examined.

## Crates to recompile
| Fix | Crates | Generic code in other crates? |
|---|---|---|
| 1, energy's form (reset a resting ledger at 64 MiB or more) | `semio-framework-value-receiving`, `semio-framework-value-native-decoding-continuation` | No. `detach` is defined once, in the archive of the continuation crate. |
| 2 | `semio-os-store-replay`, `semio-os-store-initialization-replay` | No for the changed calls: `advance_registry_birth` is defined only in its own archive; `receive<T>` is private. Some BIM archives hold other `NativeSupersessionFold` symbols, not the changed call. |

So a relink would need four crates and no BIM crate. Cargo cannot do that: it recompiles every dependent (ledger: 872 of 952 local packages; replay alone: 543; both: 872).

`ccx`'s own form of fix 1 changes job context, decode owner, state, ledger and manifest files and moves other interfaces with them. It is not a small backport.

## Do the 1223f objects still exist?
| Needed for a relink | State |
|---|---|
| Build lane `p-16c1dec9/m/u/l/q9875aa` | gone (the mounted image holds only lanes `d` and `qeabc71`) |
| Compiled archives | 778 `semio_*` `.rlib` in `~/.frz/bim-symbols-1223f.tar.gz` (268 BIM) |
| Full metadata (`.rmeta`), to compile anything against them | not archived (`lib.rmeta` inside is a stub) |
| External crates' archives | not archived |
| Unit graph and linker call | not recorded |
| Finished component and sealed source | present |

Whether the local unit cache still holds the 1223f units: not checked (a search of the stores did not finish in 10 minutes and was stopped).

## What to do
**Recommended: no 1223g. Ship both fixes with the `ccx` build**, which has them and is being compiled now.

If 1223f plus these two fixes is required, it is a full lane:
1. Overlay a copy of 1223f's sources with the four files: energy's two ledger hunks (`~/.frz/energy-tree/🧰️framework/🔨️modules/🌱️value/`, `🫴️receiving` and `🛬️decode/🫴️recipient/🔁️continuation`; 1223f's two files equal energy's base) and `_quoted` → `_exact` at the two replay calls.
2. `SOURCE=<copy> sh fix-cycle.sh ~/.l/3f08/c/9ab49d65e78f 1223g <four repository paths>`
3. `site/component.sh` (includes the function merge), then the acceptance.

The ledger reset is a stopgap for a release branch only; the lasting fix is the one in `ccx`.

**For the next time:** after a good BIM link, keep the lane (archives with `.rmeta`, unit graph, linker call), as energy does. Then a change inside non-generic framework bodies takes minutes.

## Time and memory
| Step | Time | Peak memory |
|---|---|---|
| 1223g full lane | 1223f took 83 min (16:27 to 17:50), last pass 1,092 units in 42 min. 1223g changes low crates, so expect no less. | not measured for BIM |
| Merge functions | 1.4 s (measured) | 0.75 GB (measured) |
| gzip and validation | 2.6 s (measured) | 1.3 GB (measured) |
| Relink with replaced crates, if a lane existed | energy: replace under 2 min, link about 6 min | energy: 3 GB; BIM not measured |

## After how many edits does fault 1 occur?
The code fixes the ceiling, not the rate: `commands ≈ 2,147,483,647 / bytes admitted per command`. The bytes include each command's decoded view state, not only model edits. BIM's figure is **not measured**, so there is no number to promise:

| Admitted per command (assumed) | Commands until failure |
|---|---|
| 0.1 MB | about 21,000 |
| 1 MB | about 2,100 |
| 4.5 MB | about 480 |

The only observation is energy's: about 480 edits plus two year runs, so at most about 4.5 MB per edit there. To measure BIM: read `decoder.owned_bytes()` over repeated commands, as `ccx`'s ownership law does.

## Tests before and after
| Fault | Test | Before / after |
|---|---|---|
| 1, `ccx` form | `original_manifest_decoder_ownership_law` (`manifest/metadata-tests.rs`): ownership returns to base after every command | by reading: fails on 1223f behaviour, passes on `ccx`. Not run. |
| 1, reset form | none exists. The `ccx` law would still fail (no reset below 64 MiB). Write: detach a resting ledger at 64 MiB → 0; below, or paired or in progress → unchanged. | to write |
| 2 | `native_supersession_scope_and_cancellation_…` (`initialization/🔁️replay/🧬️supersession/🧪️tests`) exercises the fold, but no case is known to leave a held remainder | not known to fail before; needs such a case |
| 2, browser | many undo and redo, then reload. `history-limit.js` does not do this. | to write |
