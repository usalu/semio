# Typed XML Clone Close Item Audit

## Production route

- XML snapshot `📸️snapshot/🦀️.rs:27–52` derives retained clone for `XmlAttr` and the recursive `XmlNode` enum. Element carries strings, `Vec<XmlAttr>`, and `Vec<XmlNode>`; text and processing-instruction variants contain strings. This creates record → field → vector → field → record nesting.
- `🧰️framework/🔨️modules/🌱️value/✨️derive/🧬️retained-clone/🦀️.rs:336–348` emits row tables and instantiates `RetainedRecordCursor` for both records and variants. `🧬️retained-clone/🧬️contract/🏗️record-cursor/🦀️.rs:161–174` holds per-variant ranges and row dispatch.
- Record `close_demands` and `close_work_demand` select the first nonterminal row, the resident erased close, a present row value, then root output/binding (330–345). The row query trait exposes close demand/work but no close items (48–56, 112–125); mutable drive delegates the actual row to field cursor close (136–154). `close_reply` caches `(demand,work,1)` (244–251), so a future item query must follow precisely the same selected row/owner and preserve its item count for recovery.
- Clone advance also performs nested cleanup: record `advance_selection` at 301–313 preserves `take_items` but constructs close-row selection from demand/work alone, defaulting to one. This matters before explicit cancellation as well as rollback.

## Frontiers and ingress

- Field `⚙️engine/📋️field/🦀️.rs:18–23` already creates `RetainedCloneSelection` for native seed release, take-box, and birth. Its close demand/work at 101, 124–128 read only demand/work from the selected frontier. For nested active child, begin-close, terminal release, source binding and bound source, the item query must use the same branch and retain the original loan/projection route.
- Cursor contract `🧬️contract/📜️clone-and-cursor-traits/🦀️.rs:52–59`: `RetainedCloneSelection::new` defaults nonzero work to one item; `with_items` is required when the selected child proves another count. Close methods at 123–141 expose demand/work, not items. `close_selected` at 175 narrows to one after physical admission: the erased-retirement patch alone does not affect this typed ingress.
- Fixed array cursor `🧬️contract/🧮️array-cursor/🦀️.rs:34–44` wraps child selection by rebuilding it without `with_items(selected.items())`, including an advance selection that can already have an explicit item count; line 62 likewise rebuilds the forwarded child selection. Vector cursor `🧬️contract/📚️vec-cursor/🦀️.rs:48–53,65` preserves items when wrapping child advance, but constructs bound child close selection from demand/work with the one-item default.
- Item count must remain coupled to the exact selected body, bound/unbound route and recovery invocation. Merely changing the top-level wrapper from one to a larger number does not make the nested typed selections exact. No actual native item count greater than one is asserted by this audit; the concern is lost evidence and narrowing at generic boundaries.
