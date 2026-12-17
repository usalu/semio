# Diagnostic list, text target and tagged field list: fixed interface (not landed yet)

Status: interface fixed, not landed yet. Crate: `semio-framework-replication-retained` (re-exported through `protocol`).

## 1. RetainedFieldList with a tag (`🪡️field/📚️list`)

```rust
list.advance_reply(source, tag, body, max, effect, reply, recover, original, map)
// map: fn(T, usize) -> R   -- the usize is the tag of this push, not the position
```
- `tag` follows `source`. The same tag must be passed on every turn of one push; a different tag in the middle of a push is refused with a static InvariantViolated error and no effect.
- The tag of a push is held from its first CLONE turn until its slot is closed; the next push may take another tag.
- Callers wanting the position pass it themselves (5D: pass `index` where it used `at`).
- `list.close_original_birth_step(original, grant) -> OriginalRetirementPoll`: runs the pending original birth of the element being closed; refuses (invariant) when `requires_original_birth()` is false.

```rust
fn removal(id: String, tag: usize) -> Removal { Removal { id, at: tag } }
list.advance_reply(Some(src), index, inner, child_max, &mut effect, reply, false, None, removal)
```

## 2. Text target

```rust
RetainedDiagnosticTarget::Text(view)   // view: TextReadView<'_>, any text source (contiguous, paged, chunked)
```
One exact reservation of `view.len()`, then windows of at most min(body, 2048) bytes; a window always moves at least one whole character. Quote with `prep.demand_targets(...)`/`target_demand` as for other variants (reserve turn quotes capacity `view.len()`; each window quotes its bytes). 2D ids are `PagedUtf8`: wrap them in a `TextReadView`.

```rust
prep.advance_targets_reply([RetainedDiagnosticTarget::Text(view)], body, max, effect, reply, false)
```

## 3. Variable target list

```rust
let mut ids = RetainedDiagnosticList::new(expected_ids);          // expected_ids = how many ids will be pushed
RetainedDiagnosticList::demand / work_demand(Option<TextReadView>, body, max)
ids.needs_source() -> bool         // true while the next turn reads an id
ids.advance_into(Some(view), body, max, effect, reply)            // one id per push, any number of turns
ids.is_done() / ids.len() / ids.expected()
ids.begin_close(); ids.close_demand(body); ids.close_work_demand(body);
ids.close_into(body, effect, reply); ids.close_original_into(original, body, effect, reply);
ids.requires_original_birth(); ids.requires_original_control(); ids.close_original_birth_step(original, grant);
ids.terminal_is_empty()
```
Each pushed id is copied with one exact reservation of `view.len()`. Hand the finished list to the diagnostic (same funded start, N = 0):

```rust
let quote = RetainedDiagnosticPreparation::<0>::start_list_demand();
prep.start_list(spec, total, &mut ids, grant)?;     // total = caller-given count printed by TotalCount; ids.is_done() required
```
A refused start leaves `ids` in place. The row's `target` is the list.

## 4. Message parts

```rust
RetainedDiagnosticPart::{Text(&'static str), Target(usize), ListCount, TotalCount, ListJoined}
```
- `ListCount`: decimal `ids.len()`; `TotalCount`: decimal `total`; `ListJoined`: ids joined by ", ".
- Cold form `"{} of {} target(s) skipped ({reason}): {}"` with `.at(ids)`:
```rust
parts: [ListCount, Text(" of "), TotalCount, Text(" target(s) skipped ("), Text(reason), Text("): "), ListJoined]
```
- The 4096-byte message bound is lifted only when the spec contains `ListJoined`. The three list parts are refused when the preparation has no list.

## 5. Re-exports (`protocol`)

`RetainedFieldList`, `RetainedDiagnosticPart`, `RetainedDiagnosticList`, `TextReadView`, next to `RetainedDiagnosticSpec` and `RetainedFieldPreparation`; explicit names, no glob.

## 6. Open

- Law `a_changed_tag_inside_a_push_is_refused_without_effect_...`: see the section "Changed-tag law" below once settled.

## 7. Details, numbers, listed slots and take_into (ready files `T/ready/detail-*`, not landed)

```rust
RetainedDiagnosticPart::Detail(usize)          // prints target slot i as it is; the slot is NOT in the row's target list
RetainedDiagnosticTarget::Number(f64)          // slot text = exactly format!("{}", x); inline buffer RETAINED_DIAGNOSTIC_NUMBER_BYTES = 1+2+323+17
```
- Detail, two ids and one real target: `parts [Text("Handle "),Detail(0),Text(" not found on node "),Detail(1),Text(" for "),Target(2),Text(".")]`, targets `[Text(x),Text(y),Text(t)]` give message `Handle X not found on node Y for T.` and target `["T"]`. Any slot variant (Text, Original, Literal, Unsigned, Number) may be a detail. The detail strings are dropped in the message-finishing turn, which quotes `release_bytes` = their capacities.
- Number: `[Text("Value is "),Detail(0)]` with `[Number(f64::NAN)]` gives `Value is NaN`; `Target(0)` lists the number text as the row target.
- List with details: `RetainedDiagnosticPreparation::<K>::start_list(spec,total,&mut ids,grant)` now accepts K >= 0 slots; every slot must be a detail (referenced by a `Detail` part) and `Target(i)` parts are refused in a listed message. The slot vector is released in the row-building turn (quoted `release_bytes`). Example (cold "targets must not repeat"): parts `[ListCount,Text(" of "),TotalCount,Text(" target(s) must not repeat \""),Detail(0),Text("\": "),ListJoined]`, targets `[Text(view)]`, then `advance_targets_into([Text(view)],...)` after `start_list`.
- `RetainedDiagnosticPreparation::<N>::take_into_demand() -> RetirementDemand` and
  `prep.take_into(&mut Vec<MutationMessage>, grant) -> RetainedWorkOutcome<Option<RetainedCloneProgress>, OriginalRetirementFailure>`: moves the one finished message into SPARE capacity of the caller's list (push without allocation) and frees the row vector inside the funded turn; the receipt carries `released_bytes = size_of::<MutationMessage>()` and heap equals receipt. A short grant returns `Ok(None)` with nothing changed; a list without a spare slot (`len == capacity`) is refused with OwnershipLimit and no effect, so reserve one slot before. Quote: copy `size_of::<Vec<MutationMessage>>()+size_of::<MutationMessage>()`, release `size_of::<MutationMessage>()`, depth 1, work 1.
