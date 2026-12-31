# 🪢️ The job and value set of g1-m02 and g1-m08: who else holds a text of its own (31 December, 20:15)

## Result

**g1-m11 holds five own texts among the 41 files that neither stage carries, and they cannot be joined tonight: a landing would set them aside.** g1-m08's four later additions are joined into a new stage. g1-m02 loses nothing.

| Stage (`~/.local/share/semio/`) | Sum (first 16) | Files |
|---|---|---|
| `norm-deferred-and-original-digest-stage` (being compiled, unchanged) | `9eb0b1d08864dd5e` | 41 |
| `norm-deferred-and-original-digest-joined-stage` (new, not compiled, not tested) | `7c1e683a7fb3bdd0` | 41 |

Asked with the functions of `own-texts.py` for the 41 files at 20:08: all 15 Macs of its list answered (g1-m15, m18, m21 last, once). Every own text found is secured. Every one of them is a direct edit on live's present text.

| Mac | File (below `🧵️job/`) | Sum | Own lines (+/−) | Result |
|---|---|---|---|---|
| m02 | `🦀️.rs` | `ebcf60207fe7` | +3 | contained in both stages |
| m08 | `🦀️.rs` | `d65a6aefeeb6` | +2 | contained in both stages |
| m08 | `⏱️context/🧪️testkit/🦀️.rs` | `4acc39951f16` | +1 −1 | joined: three more names in one `pub use`; the stage's lines stand after it |
| m08 | `♻️retirement/🎟️context/🧪️tests/🦀️.rs` | `219ded1214f4` | +1 −1 | joined |
| m08 | `🏭️construction/🦀️.rs` | `7b7f55c96ea7` | +3 −1 | joined (`holds_attempt`) |
| m08 | `🚦️clock-stride-and-job-protocol/🦀️.rs` | `310404075177` | +2 | joined (`applied_progress`) |
| m11 | `🦀️.rs` | `f2ecb4af9d9a` | +3 | **not joined**: mounts `🔔️confirmation/🦀️.rs`, which no copy at hand has |
| m11 | `👷️worker/🧰️mounted-and-batch-sessions/🦀️.rs` | `b2fed1ca4d93` | +30 | **not joined**: uses `crate::preview::MountedPreviewLoan` and more, which live's `🔭️preview` does not define |
| m11 | `👷️worker/🧵️worker-job-session/🦀️.rs` | `eb08f4decf1e` | +19 −2 | **not joined**: fills `preview_loan` and `preview_delivered`, which live's `WorkerJobOutcome` does not have |
| m11 | `📬️outcome/⏸️continuation/📤️owner/🦀️.rs` | `a16860e2e2a9` | +1 −1 | **not joined**: same line as the stage, see below |
| m11 | `🚦️clock-stride-and-job-protocol/🦀️.rs` | `634d0efc5c21` | +12 | **not joined**: belongs to the same feature |

Not asked (not on the list of 15): from the hub's copy only g1-m05 (Windows, sync off, so nothing arrives there now) differs, in two files:

| Mac | File | Sum, day | Own against live | Result |
|---|---|---|---|---|
| m05 | `♻️retirement/🎟️context/🦀️.rs` | `84ab8e35f9bb`, 24 Dec | 3 lines of its own, lacks 3 of live's: an older wording at the same places | not joined; read it before g1-m05 sends again |
| m05 | `♻️retirement/🎟️context/🧪️tests/🦀️.rs` | `a470c40fd306`, 24 Dec | +18, 14 not in the stage: the law `a_spent_stock_waits_and_only_a_demand_beyond_the_tenure_is_refused` | not joined; it needs g1-m05's fixture `spentStock` |

## What the joined set has more

The four rows marked "joined": the testkit re-exports `NativeWorkQuoteRefusal`, `NativeWorkQuoteRefusalScope` and `NativeConstructionRefusalScope` (all three are defined by the stage's receiving testkit), one changed line in the retirement context test, `holds_attempt` with `terminal_is_empty` built on it, and the default method `applied_progress`. No two authors among g1-m02 and g1-m08 say different things.

## Where g1-m11 and the set write the same place (shown, not settled)

```rust
// 📤️owner, live:  pub use protocol::{InteractiveJob,JobThreadTransfer};
// stage (m02):     pub use protocol::{InteractiveCloseSelection,InteractiveJob,JobThreadTransfer};
// g1-m11:          pub use protocol::{ConfirmationIdentity,InteractiveJob,JobThreadTransfer};
```
Both names can stand in one line. In the job protocol both add declarations side by side (the set: `InteractiveCloseSelection`, `selected_close_quote`; g1-m11: `ConfirmationIdentity`, `requires_mounted_preview`, `confirm`). No contradiction is in sight; what is missing is the other half of g1-m11's feature.

## Names the neighbours import

Read in the unsent copies of 30 December, the set-aside copies and today's secured texts of g1-m02 (815 Rust files) and g1-m08 (801), paths into `semio_framework_job` and `semio_framework_value` only; no walk.

| Mac | Name | Where it is |
|---|---|---|
| m02 | `semio_framework_value::serde_json::to_writer` | a re-exported library; nothing to carry |
| m08 | `semio_framework_value::paged::PaidPagedBytesCopy` | defined in another own file of g1-m08 outside the set: that half of g1-m08 is still unsent |
| m08 | `semio_framework_job::close_with_self_funded_context` (tiff tests, 30 Dec) | defined in no text at hand |

No name that g1-m02's or g1-m08's neighbours import from the 41 files is in their versions of them and missing from the set.

## Doubts

1. **g1-m11.** What to do is not mine to settle: get g1-m11's other half first (the confirmation file, the preview module, `WorkerJobOutcome`), or land and let its five texts be set aside (they are secured). g1-m11 was asked about its plugin work; this is in `🧵️job`.
2. The joined stage is not compiled. Its four additions were merged without a compiler; `testkit` had one adjacent clash that I put one after the other.
3. The names check follows `use` lines and full paths by name; names brought in by `*` and method calls are not seen.
4. g1-m08 has further own files in `🧵️job` outside the set (`⏱️context` ledger, facade and tests of 30 December, `🛬️receiving` state and tests of today). They are not touched by a landing, but they are the rest of g1-m08's work.
