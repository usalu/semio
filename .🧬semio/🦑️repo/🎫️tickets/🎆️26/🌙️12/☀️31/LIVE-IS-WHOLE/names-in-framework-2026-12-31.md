# 🔤️ Missing names in the framework modules and dev (31 December, evening)

From `🗑️generated/names/`: 30 findings. Stage `~/.local/share/semio/framework-test-names-stage`, 8 files on live. Nothing compiled.

| # | Finding (count) | Where | Verdict | Reason | Done |
|---|---|---|---|---|---|
| 1 | `export…artifacts::pdf` (1) | `✏️s/🧑‍💻dev` test of generation2d | real, **product code** | the pdf and dwg export serializers were mounted under `import::deserializers` (twice the names `pdf` and `dwg` there), and `export` lacked them while the lib itself calls `export…pdf` | mended: two module blocks moved |
| 2 | `paged_swap_bytes` (1) | process host-capacity test | real | never written; fixture `swap-baseline.json` and the TS twin define it | mended, used by the Linux and macOS readers; Linux now leaves traffic unmeasured when one direction is missing, as the twin does |
| 3 | `JobPayloadAuthority::admit` 3 of 4 (2) | actor tests | real | the fourth argument is the allocation marker | mended with `&mut None`, as the job tests do; the tests measure the heap themselves |
| 4 | `borrowed_document`, `owned_wire` (2) | pack encode cursor companion | real | the modules are private to the crate that the companion reexports | mended: `use crate::{…}` |
| 5 | `FactoryChildSlot`, `FactoryProducerReply`, `…Complete`, `FactoryRetirementTicket`, `permits`, `shared`, `vector` (7) | factory companion | real | relative paths that nothing brings into scope; `permits` is not public and unused; `crate::driven` and `crate::observe_retirement_allocations` were not at the root either | mended: full paths, `driven` mounted at the root |
| 6 | `observe_retirement_allocations` 2 of 1 (1) | paged receive work test | **false** | one closure; the comma inside `PagedMap<u64,8>` was counted | none |
| 7 | `RetainedAllocationEffect::new` 3 of 4 (2) | call test, decode construction test | real | the fourth argument is the funded work sink | **not mended**, see below |
| 8 | `NativeDecode{Work,Allocation}Issuer`, `…WorkRecipient`, `NativeConstructionRecipientIssuer`, `NativeDecodeConstructionRecipient` (10) | decode retirement, work and construction tests | real | that API is defined nowhere; product code now has `OriginalWork…` with other shapes | **not mended** |
| 9 | `ValueEqualityStep` (1) | equality test `effect.rs` | real | `OriginalValueEquality` now answers through `advance_into` with a reply; `🌱️intrinsic/🧪️tests.rs` calls the old helpers | **not mended** |
| 10 | `close_factory_ticket` 2 of 3 (1) | pack wire test | real | takes an effect now; the whole harness is grant-based | **not mended** |
| 11 | `preflight_retained_diff`, `NativeDecodeConstructionRecipient` (2) | replication tests | real | same move to reply- and work-shaped calls | **not mended** |

Totals: 29 real, 1 false; 13 mended, 16 left.

## Left: one cause (rows 7 to 11)

These tests were written for calls by grant. The product moved to effects with funded work and borrowed replies (the effect contract changed on 25.12, most of these tests are of 20.12). A name or an argument alone does not mend them: each harness has to be rewritten, and what it asserts about work counts has to be derived again. That is work for whoever moved the contract, or a task of its own with a compiler at hand.

## Lost texts and the store

`lost-g1-m14-all` and `lost-g1-m14-2026-12-24` hold 53 framework Rust texts; one names one of these findings (`preflight_retained_diff`, in the sequence test, not the file that fails).

The history of 5066 stored paths around these files (all snapshots and heads, 2217 texts) holds no definition of `paged_swap_bytes`, the `NativeDecode…` types, `ValueEqualityStep` or `preflight_retained_diff`. For all 8 staged files live is the newest stored text. Claims: none on these files (the claimed `🧵️job`, `🎒️pack/🔤️json` and actor TypeScript files are not touched).

## Name check over the stage

`rust-names.py` with the stage laid over (finished 20:22) on process, actor, pack, value and dev: 15 findings, all of them the false one (row 6) or the left ones of rows 7 to 10; none of the mended ones remains. Replication was not run again (nothing staged there).

## Crates to compile

- `semio-s-artifact-procedural-2d-io` and the test `generation2d-example-export` (`✏️s/🧑‍💻dev`)
- `semio-framework-capacity-sampling` with its tests (on Linux and on macOS: each reader differs)
- `semio-framework-value-factory-tests`
- `semio-framework-pack-record-encode-cursor-tests`
- `semio-framework-actor-retained-turn` tests, and the test target of its `💼️job/📥️source` (crate name not looked up)

Inferred, not measured: that these compile. The name check does not judge globbed or method calls, so the two companions may show further errors.
