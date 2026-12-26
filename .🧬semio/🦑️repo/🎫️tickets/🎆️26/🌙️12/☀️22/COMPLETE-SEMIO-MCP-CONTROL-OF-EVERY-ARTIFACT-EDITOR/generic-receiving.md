# Generic typed receiving of one message Poll

Native debug law, fleet run of 2026-12-24 13:32 (`.cache/f/remote-operations/day/generic-receiving-fleet-132847/cargo.log`), `turn-src` (with the small-error change).

| wire | steps | work units | admissions | bytes charged as moved | capacity | root quotes |
| --- | --- | --- | --- | --- | --- | --- |
| 321 B | 102 | 4,832 | 3,457 | 854,123 | 304,575 | 595 |
| 1,000 B | 114 | 6,885 | 4,832 | 858,883 | 305,933 | 600 |
| 4,000 B | 160 | 15,952 | 10,900 | 878,551 | 311,933 | 624 |

Per added byte: 0.02 steps, 3 work units, 2 admissions, 7 bytes. The cost is per **message**, not per byte; the earlier "1.1 M instructions per byte" was wrong. 20 Receive steps at every size take 73 to 152 ms of a debug build.

## Which owner is moved

Not known yet. 854 KB is what the ledger charges as moved, not a measured `memmove`. The guest profile of the same message (373 M instructions, 6,170 host steps) has no `memmove` among its top self items: it has the record and enum machines, the demand quote descending through them, `memcmp` and `has_no_retained_custody`. So keeping a large owner in place is not expected to remove most of the guest cost; no gain is promised for it. Row `generic-receiving-fleet2` lists every step that charges 4 KB or more, with its phase, and the owner sizes.

## Which message kinds still use the generic receiver after message-poll

Linear receivers: empty, wake, command page, ordinary open, lifecycle acknowledgement, message (Shell and Backbone). In the measured sessions (open with 0 and 7 edits, `history_get`, `artifact_state`, `action_prepare`, `action_invoke`) every input step count other than the bind's is that of those receivers (about 60 to 70 steps each). **So after message-poll none of these calls uses the generic receiver**, and correcting it gains nothing for an open or an invoke. `ui_state` does not reach the guest.

Still generic: patch acknowledgements and rejections, UI intents, surface events, completions of requests and jobs, cold document pair pages, instance close. That is what a shell with a mounted UI and a hub-backed space send; none was in the measured sessions.

## The 2,976-byte refusal

No refusal happens. The probe names one site, `🛬️decode/🏭️construction/📦️effect/🧳️frame/🦀️.rs:445` (the same pattern at 455, 486, 488, 490):

```rust
if self.receipt_primary.primary.is_none(){self.receipt_primary.primary=marker_mismatch(self.actual,progress)}
```

`marker_mismatch` answers `None` on every good step. With the small-error change, writing through `DerefMut` creates the boxed holder first, so **every successful step allocates 2,976 bytes to store `None`**, outside every receipt. Many other sites copy `failure.child` (usually `None`) the same way.

- This is a defect of the small-error change, not an uncounted refusal. `live-next` does not carry it; `final-src`, `turn-src`, the note build `batch` and the gateways measured today do.
- If the change is wanted later: no `DerefMut`; writers set a cause through a method that does nothing for `None`. Then only real refusals allocate, and counting them is the remaining question.
